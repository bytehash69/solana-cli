use solana_client::rpc_client::RpcClient;
#[allow(unused_imports)]
use solana_sdk::{
    self, pubkey,
    signature::Signature,
    signer::{Signer, keypair::Keypair},
};
#[allow(deprecated)]
use solana_sdk::{
    pubkey::Pubkey, signer::EncodableKey, system_instruction, transaction::Transaction,
};
use std::{
    io::{self, Write, stdin},
    str::FromStr,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

#[tokio::main]
#[allow(unused_mut)]
async fn main() {
    let url = "https://api.devnet.solana.com";

    let client = RpcClient::new(url.to_string());

    let mut pubkey: Pubkey;
    let mut keypair: Keypair;
    let mut path = String::new();
    let mut public_intiate = String::new();

    println!("\n======== Welcome to Byte's solana cli ======== \n");

    print!("🔑 Do you have an existing keypair ? (Y/N) : ");
    io::stdout().flush().unwrap();
    stdin()
        .read_line(&mut public_intiate)
        .expect("❌ Invalid input");
    let public_intiate = public_intiate.trim();

    match public_intiate {
        "Y" | "y" => {
            print!("📂 Enter your Keypair path: ");
            io::stdout().flush().unwrap();

            stdin().read_line(&mut path).expect("❌ Invalid input");
            path = path.trim().parse().expect("❌ Invalid path");

            keypair = Keypair::read_from_file(path).unwrap();
            pubkey = keypair.pubkey();
            println!("✅ Your pubkey: {pubkey}");
        }
        "N" | "n" => {
            println!("⚙️ Generating your keypair ...... ");
            keypair = create_key_pair();
            println!("✅ Your keypair is generated !");
            pubkey = keypair.pubkey();
            println!("🔑 Your pubkey is : {}", pubkey);
        }
        _ => {
            panic!("⚠️ Invalid input !");
        }
    }

    loop {
        println!("\n======== Options ========");
        println!("\n1. Airdrop SOL");
        println!("2. Check balance");
        println!("3. Transfer SOL");
        println!("4. Exit");
        println!("\n=========================");

        print!("\n Waiting for your command : ");
        io::stdout().flush().unwrap();
        let mut option = String::new();
        stdin().read_line(&mut option).expect("❌ Invalid input");
        let option: i32 = option.trim().parse().expect("❌ Invalid option");

        match option {
            1 => {
                print!("\n💰 Enter the SOL amount you want to airdrop ? (0-1)");
                io::stdout().flush().unwrap();
                let lamports = get_amount();
                println!("⏳ Requesting for airdrop ...... ");
                req_airdrop(&client, &pubkey, lamports);
            }
            2 => {
                print!("\n⏳ Checking your balance ...... ");
                io::stdout().flush().unwrap();
                check_balance(&client, &pubkey);
            }
            3 => {
                print!("\n🔑 Enter the receiver's pubkey: ");
                io::stdout().flush().unwrap();

                let receiver = check_pubkey();
                let amount = get_amount().checked_mul(1000000000).unwrap();

                transfer_sol(&client, &keypair, &receiver, amount);
            }
            4 => {
                println!("👋 Exiting... Have a great day!");
                break;
            }
            _ => {
                println!("⚠️ Invalid input !");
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
        Ok(data) => {
            println!(
                "\n🎉 Airdrop successful! 
            \nHere's your signature: {data}"
            );
        }
        Err(e) => println!("❌ {e}"),
    }
}

fn check_balance(client: &RpcClient, public_key: &Pubkey) {
    let balance = client.get_balance(public_key);

    match balance {
        Ok(data) => {
            let solbalance = data as f64 / 1_000_000_000 as f64;
            println!("\n💰 Your balance is : {} SOL", solbalance);
        }
        Err(e) => panic!("❌ {e}"),
    }
}

fn transfer_sol(client: &RpcClient, sender: &Keypair, receiver: &Pubkey, amount: u64) {
    let recent_blockhash = client.get_latest_blockhash().unwrap();

    let ix = system_instruction::transfer(&sender.pubkey(), &receiver, amount);
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&sender.pubkey()),
        &[sender],
        recent_blockhash,
    );

    // Start loading animation in a background thread
    let stop = Arc::new(AtomicBool::new(false));
    let stop_clone = stop.clone();
    let handle = thread::spawn(move || loading_animation(stop_clone));

    // Actual transaction
    let result = client.send_and_confirm_transaction(&tx);

    // Stop animation
    stop.store(true, Ordering::SeqCst);
    handle.join().unwrap();

    match result {
        Ok(sig) => {
            println!(
                "\n✅ {amount} lamports successfully transferred to {receiver}, 
                \nSignature: {sig}"
            );
            println!("Verify: https://explorer.solana.com/tx/{sig}?cluster=devnet")
        }
        Err(e) => panic!("❌ {e}"),
    }
}

fn check_pubkey() -> Pubkey {
    let mut input = String::new();
    stdin().read_line(&mut input).expect("❌ Invalid input");
    let input = input.trim();
    match Pubkey::from_str(input) {
        Ok(pubkey) => pubkey,
        Err(e) => panic!("❌ {e}"),
    }
}

fn get_amount() -> u64 {
    print!("\n💰 Enter amount of sol to be transferred : ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    stdin().read_line(&mut input).expect("❌ Invalid input");

    let input: f64 = input.trim().parse().expect("❌ Invalid number");
    (input) as u64
}

fn loading_animation(stop: Arc<AtomicBool>) {
    let mut dots = 1;
    while !stop.load(Ordering::SeqCst) {
        let dot_str: String = ".".repeat(dots);
        print!("\r⏳ Transfer sol {dot_str}"); // overwrite same line
        io::stdout().flush().unwrap();
        std::io::Write::flush(&mut std::io::stdout()).unwrap();
        dots = if dots >= 5 { 1 } else { dots + 1 };
        thread::sleep(Duration::from_millis(500));
    }
    println!("\r✅ Done!               ");
}
