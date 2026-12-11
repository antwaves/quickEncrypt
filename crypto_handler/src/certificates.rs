use rcgen::{
    BasicConstraints, CertificateParams, DistinguishedName, DnType, IsCa, KeyPair, KeyUsagePurpose, SanType, Issuer,
    ExtendedKeyUsagePurpose, 
};
use std::{fs, net::Ipv4Addr};


/// Makes the certificate and private key for a new server, and writes them to a file; panics if no root CA pem files present
pub fn make_server(ca_cert_file_name : &str, ca_private_key : &str, server_cert_file_name : &str, server_priv_key_file_name : & str) -> Result<(), rcgen::Error> {
    let ca_cert_pem = match fs::read_to_string(ca_cert_file_name) {
        Ok(cert) => cert,
        Err(e) => {
            eprintln!("Failed to open file with name \"{ca_cert_file_name}\" with error {e} when trying to open certificate");
            return Err(rcgen::Error::CouldNotParseCertificationRequest)
        }
    };

    let ca_key_pem = match fs::read_to_string(ca_private_key)  {
        Ok(cert) => cert,
        Err(e) => {
            eprintln!("Failed to open file with name \"{ca_cert_file_name}\" with error {e} when trying to open private key");
            return Err(rcgen::Error::CouldNotParseCertificationRequest)
        }
    };

    let ca_key_pair = KeyPair::from_pem(&ca_key_pem)?;
    let issuer = Issuer::from_ca_cert_pem(&ca_cert_pem, ca_key_pair)?;

    let mut server_params = CertificateParams::new(vec!["localhost".to_string()])?;
    server_params
        .subject_alt_names
        .push(SanType::IpAddress(std::net::IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))));

    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, "localhost".to_string());
    server_params.distinguished_name = dn;

    server_params.key_usages = vec![KeyUsagePurpose::DigitalSignature, KeyUsagePurpose::KeyEncipherment];
    server_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];

    let server_key_pair = KeyPair::generate()?;
    let server_cert = server_params.signed_by(&server_key_pair, &issuer)?;

    write_certificate(server_priv_key_file_name, &server_key_pair.serialize_pem());
    write_certificate(server_cert_file_name, &server_cert.pem());

    Ok(())
}

/// Makes the certificate and private key for a new certificate authority, and writes them to a file
pub fn make_certificate_authority(cert_file_name : &str, priv_key_file_name : &str) -> Result<(), rcgen::Error> {
    let mut params = CertificateParams::default();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, "quickEncrypt CA");
    dn.push(DnType::OrganizationName, "quickEncrypt Server");
    params.distinguished_name = dn;
    params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];

    let key_pair = KeyPair::generate()?;
    let root_cert = params.self_signed(&key_pair)?;

    write_certificate(cert_file_name, &root_cert.pem());
    write_certificate(priv_key_file_name, &key_pair.serialize_pem());

    Ok(())
}

/// Writes a cerficiate to a file and panics if it fails
fn write_certificate(file_name : &str, certificate : &str) {
    if let Err(e) = fs::write(file_name, certificate) {
        panic!("ERROR WHEN WRITING CERTIFICATE {e}")
    }
}

