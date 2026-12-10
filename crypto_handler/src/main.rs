use crypto_handler::certificates::{self, make_certificate_authority, make_server};

fn main() {
    make_certificate_authority("CA_pub.pem", "CA_priv.pem");
    make_server("CA_pub.pem", "CA_priv.pem", "server_pub.pem", "server_priv.pem");
}