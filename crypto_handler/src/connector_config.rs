use std::sync::Arc;
use std::io::BufReader;
use std::fs::File;

use tokio_rustls::{rustls::{ClientConfig, ServerConfig, RootCertStore}};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};


pub fn create_client_config(cert_file_path : &str) -> Result<Arc<ClientConfig>, std::io::Error>{
    let mut root_store = RootCertStore::empty();
    let cert_file = match File::open(cert_file_path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Failed to open {cert_file_path} with error {e}");
            return Err(e)
        },
    };
    let mut reader = BufReader::new(cert_file);

    for cert in rustls_pemfile::certs(&mut reader) {
        let certificate = match cert {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to parse certificate with error {e}");
                continue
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

pub fn create_server_config(cert_file_path : &str) -> Result<Arc<ServerConfig>, std::io::Error> {
    let certs : Vec<_> = CertificateDer::pem_file_iter("server_certs/server_pub.pem")
        .expect("Could not unwrap read iter")
        .collect::<Result<Vec<_>, _>>()
        .expect("Could not unwrap collected certificates");

    
    let private_key =  PrivateKeyDer::from_pem_file("server_certs/server_priv.pem").unwrap();

    println!("{certs:?}, {private_key:?}");

    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, private_key)
        .unwrap();

    Ok(Arc::new(config))
}