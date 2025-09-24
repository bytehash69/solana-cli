use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
#[allow(unused_imports)]
use solana_sdk::{
    self, pubkey,
    signature::Signature,
    signer::{Signer, keypair::Keypair},
};
use std::{io::stdin, str::FromStr};

#[tokio::main]
#[allow(unused_mut)]
async fn main() {
    let url = "https://api.devnet.solana.com";

    let client = RpcClient::new(url.to_string());

    let mut public_key: Pubkey;

    let mut public_intiate = String::new();
    println!("Do you have an existing public key ? ( Y/N )");
    stdin()
        .read_line(&mut public_intiate)
        .expect("Invalid input");
    let public_intiate = public_intiate.trim();

    match public_intiate == "Y" {
        true => {
            println!("Paste your public key: ");
            let mut input = String::new();
            stdin().read_line(&mut input).expect("Invalid input");
            let input = input.trim();
            public_key = match Pubkey::from_str(input) {
                Ok(pubkey) => pubkey,
                Err(e) => panic!("{e}"),
            };
        }
        false => {
            println!("Generating your keypair ...... ");
            let key_pair = create_key_pair();
            println!("Your keypair is generated !");
            let pubkey = key_pair.pubkey();
            println!("Your pubkey is : {}", pubkey);
            public_key = pubkey;
        }
    }

    loop {
        println!("You can choose the options:");
        println!("1.Click if you want airdrop solana");
        println!("2.Click if you check current balance");
        println!("3.Click if you want to exit");

        let mut option = String::new();
        stdin().read_line(&mut option).expect("Invalid input");
        let option: i32 = option.trim().parse().expect("Invalid option");

        match option {
            1 => {
                println!("Enter the sol amount you want to airdrop ? (0-1)");
                let mut input = String::new();
                stdin().read_line(&mut input).expect("Invalid input");

                let input: f64 = input.trim().parse().expect("Invalid number");
                let lamports = (input * 1_000_000_000.0) as u64;

                req_airdrop(&client, &public_key, lamports);
                println!("Requesting for airdrop ...... ");
            }
            2 => {
                println!("Checking your balance ...... ");
                check_balance(&client, &public_key);
            }
            3 => {
                break;
            }
            _ => {
                println!("Invalid input !")
            }
        }
    }
}

fn create_key_pair() -> Keypair {
    let keypair = Keypair::new();
    keypair
}

fn req_airdrop(client: &RpcClient, public_key: &Pubkey, lamports: u64) {
    let response = client.request_airdrop(public_key, lamports);
    match response {
        Ok(data) => println!("Airdrop is successfull hear your sign : {data}"),
        Err(e) => println!("{e}"),
    }
}

fn check_balance(client: &RpcClient, public_key: &Pubkey) {
    let balance = client.get_balance(public_key);

    match balance {
        Ok(data) => {
            let solbalance = data as f64 / 1_000_000_000 as f64;
            println!("Your balance is : {}", solbalance)
        }
        Err(e) => panic!("{e}"),
    }
}
