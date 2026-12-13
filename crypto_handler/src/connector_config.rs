use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;

use rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
use tokio_rustls::rustls::{ClientConfig, RootCertStore, ServerConfig};

pub fn get_or_create_tls_config(cert_path: &Path) -> Arc<ClientConfig> {
    match get_client_config(&cert_path) {
        Ok(config) => config,
        _ => {
            match cert_path.parent() {
                Some(parent) => {
                    if !parent.exists() {
                        std::fs::create_dir(parent)
                            .expect("Failed to create directory for certificate");
                    }
                }
                None => (),
            }

            if !cert_path.exists() {
                File::create_new(cert_path).expect("Failed to create certificate file");
            }

            get_client_config(cert_path).expect("Failed to open/create certificates")
        }
    }
}

fn get_client_config(cert_path: &Path) -> Result<Arc<ClientConfig>, std::io::Error> {
    let mut root_store = RootCertStore::empty();
    let cert_file = match File::open(cert_path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Failed to open {cert_path:?} with error {e}");
            return Err(e);
        }
    };
    let mut reader = BufReader::new(cert_file);

    for cert in rustls_pemfile::certs(&mut reader) {
        let certificate = match cert {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to parse certificate with error {e}");
                continue;
            }
        };
        if let Err(e) = root_store.add(certificate) {
            eprintln!("Failed to add certificate to store with error {e}");
        }
    }

    let config = ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

pub fn get_server_config(
    cert_path: &Path,
    priv_key_path: &Path,
) -> Result<Arc<ServerConfig>, std::io::Error> {
    let certs: Vec<_> = CertificateDer::pem_file_iter(cert_path)
        .expect("Could not unwrap read iter for cert file {cert_path:?}")
        .collect::<Result<Vec<_>, _>>()
        .expect("Could not unwrap collected certificates for cert file {cert_path:?}");

    let private_key = PrivateKeyDer::from_pem_file(priv_key_path).unwrap();

    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, private_key)
        .unwrap();

    Ok(Arc::new(config))
}
