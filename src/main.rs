use anchor_client::{Client, Cluster};
// use solana_sdk::commitment_config::CommitmentConfig;
// use solana_sdk::{signature::read_keypair_file, signer::Signer};
use anchor_client::solana_sdk::pubkey::Pubkey;
use anchor_client::solana_sdk::signature::{read_keypair_file, Signer};

use std::rc::Rc;
use std::str::FromStr;

fn main() {
    let keypair_path = "//wsl.localhost/Ubuntu-24.04/home/dev/.config/solana/id.json";
    // let payer = Rc::new(read_keypair_file(keypair_path).expect("failed to read keypair"));
    let payer = Rc::new(read_keypair_file(keypair_path).expect("failed to read keypair"));

    let client = Client::new(Cluster::Localnet, payer.clone());
    println!("{}", payer.pubkey());
    let pid = Pubkey::from_str("CUiE3zokcqrzQxDveCjL7x4edhUZuGDbSyCVrxnzyJNu")
        .expect("Major Internal Error");
    let program = client.program(pid);
}
