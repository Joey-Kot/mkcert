use crate::cert::Ca;
use anyhow::{Result, anyhow};
use num_bigint::BigUint;
use std::ptr;
use windows::Win32::Security::Cryptography::{
    CERT_CONTEXT, CERT_STORE_ADD_REPLACE_EXISTING, CertAddEncodedCertificateToStore,
    CertCloseStore, CertDeleteCertificateFromStore, CertDuplicateCertificateContext,
    CertEnumCertificatesInStore, CertOpenSystemStoreW, HCERTSTORE, PKCS_7_ASN_ENCODING,
    X509_ASN_ENCODING,
};
use windows::core::PCWSTR;
use x509_parser::prelude::{FromDer, X509Certificate};

pub fn install(ca: &Ca) -> Result<bool> {
    let store = WindowsRootStore::open()?;
    store.add_certificate(&ca.cert_der)?;
    Ok(true)
}

pub fn uninstall(ca: &Ca) -> Result<bool> {
    let store = WindowsRootStore::open()?;
    let wanted = BigUint::from_bytes_be(ca.cert.tbs_certificate().serial_number().as_bytes());
    let deleted = store.delete_serial(&wanted)?;
    if !deleted {
        return Err(anyhow!("delete cert: no certs found"));
    }
    Ok(true)
}

struct WindowsRootStore {
    handle: HCERTSTORE,
}

impl WindowsRootStore {
    fn open() -> Result<Self> {
        let name: Vec<u16> = "ROOT\0".encode_utf16().collect();
        // SAFETY: the UTF-16 string is NUL-terminated and remains alive for the call.
        let handle = unsafe { CertOpenSystemStoreW(None, PCWSTR(name.as_ptr())) }
            .map_err(|error| anyhow!("open root store: {error}"))?;
        Ok(Self { handle })
    }

    fn add_certificate(&self, certificate: &[u8]) -> Result<()> {
        // SAFETY: the store handle is valid for self's lifetime and the byte slice is valid.
        unsafe {
            CertAddEncodedCertificateToStore(
                self.handle,
                X509_ASN_ENCODING | PKCS_7_ASN_ENCODING,
                certificate,
                CERT_STORE_ADD_REPLACE_EXISTING,
                None,
            )
        }
        .map_err(|error| anyhow!("add cert: {error}"))?;
        Ok(())
    }

    fn delete_serial(&self, wanted: &BigUint) -> Result<bool> {
        let mut previous: *const CERT_CONTEXT = ptr::null();
        let mut deleted = false;
        loop {
            // SAFETY: Windows owns the returned context. Passing the previous context advances
            // enumeration as documented by CertEnumCertificatesInStore.
            previous = unsafe { CertEnumCertificatesInStore(self.handle, Some(previous)) };
            if previous.is_null() {
                break;
            }
            // SAFETY: a non-null CERT_CONTEXT returned by Windows is valid until the next enum.
            let context = unsafe { &*previous };
            // SAFETY: pbCertEncoded points to cbCertEncoded bytes owned by the certificate context.
            let bytes = unsafe {
                std::slice::from_raw_parts(context.pbCertEncoded, context.cbCertEncoded as usize)
            };
            let matches = X509Certificate::from_der(bytes)
                .ok()
                .is_some_and(|(_, cert)| BigUint::from_bytes_be(cert.raw_serial()) == *wanted);
            if !matches {
                continue;
            }
            // SAFETY: previous is a live certificate context.
            let duplicate = unsafe { CertDuplicateCertificateContext(Some(previous)) };
            if duplicate.is_null() {
                return Err(anyhow!("failed duplicating certificate context"));
            }
            // SAFETY: duplicate is an owned context and deletion consumes it.
            unsafe { CertDeleteCertificateFromStore(duplicate) }
                .map_err(|error| anyhow!("failed deleting certificate: {error}"))?;
            deleted = true;
        }
        Ok(deleted)
    }
}

impl Drop for WindowsRootStore {
    fn drop(&mut self) {
        // SAFETY: handle was opened by CertOpenSystemStoreW and is closed exactly once here.
        unsafe {
            let _ = CertCloseStore(self.handle, 0);
        }
    }
}
