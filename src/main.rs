use anchor_client::{Client, Cluster};
use solana_sdk::commitment_config::CommitmentConfig;
use solana_sdk::signature::read_keypair_file;
use std::rc::Rc;

fn main() {
    let rpc = RpcClient::new("http://127.0.0.1:8899".to_string());
    println!("Connected!");
}
