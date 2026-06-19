use {
    anchor_lang::{
        solana_program::{instruction::Instruction, pubkey::Pubkey},
        system_program, AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

const PROGRAM_SO: &str = "../../../target/deploy/tip_jar.so";

fn svm_with_program() -> Option<LiteSVM> {
    let mut svm = LiteSVM::new();
    let program_so = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(PROGRAM_SO);

    match std::fs::read(&program_so) {
        Ok(bytes) => {
            svm.add_program(tip_jar::id(), &bytes).unwrap();
            Some(svm)
        }
        Err(_) => {
            eprintln!(
                "Skipping LiteSVM test because {} is missing. Run `anchor build`.",
                program_so.display()
            );
            None
        }
    }
}

fn send_ix(
    svm: &mut LiteSVM,
    instruction: Instruction,
    payer: &Keypair,
    signers: &[&Keypair],
) -> litesvm::types::TransactionResult {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();

    svm.send_transaction(tx)
}

fn tip_jar_address(owner: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[tip_jar::TIP_JAR_SEED, owner.as_ref()], &tip_jar::id())
}

fn initialize_ix(owner: &Keypair, tip_jar: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        tip_jar::id(),
        &tip_jar::instruction::Initialize {}.data(),
        tip_jar::accounts::Initialize {
            tip_jar,
            owner: owner.pubkey(),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    )
}

fn tip_ix(tipper: &Keypair, tip_jar: Pubkey, amount: u64) -> Instruction {
    Instruction::new_with_bytes(
        tip_jar::id(),
        &tip_jar::instruction::Tip { amount }.data(),
        tip_jar::accounts::Tip {
            tip_jar,
            tipper: tipper.pubkey(),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    )
}

fn withdraw_ix(owner: &Keypair, tip_jar: Pubkey, amount: u64) -> Instruction {
    Instruction::new_with_bytes(
        tip_jar::id(),
        &tip_jar::instruction::Withdraw { amount }.data(),
        tip_jar::accounts::Withdraw {
            tip_jar,
            owner: owner.pubkey(),
        }
        .to_account_metas(None),
    )
}

fn get_tip_jar(svm: &LiteSVM, tip_jar: &Pubkey) -> tip_jar::TipJar {
    let account = svm.get_account(tip_jar).unwrap();
    let mut data = account.data.as_slice();

    tip_jar::TipJar::try_deserialize(&mut data).unwrap()
}

fn lamports(svm: &LiteSVM, pubkey: &Pubkey) -> u64 {
    svm.get_account(pubkey).unwrap().lamports
}

#[test]
fn test_initialize() {
    let Some(mut svm) = svm_with_program() else {
        return;
    };

    let owner = Keypair::new();
    let (tip_jar, bump) = tip_jar_address(&owner.pubkey());
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();

    let res = send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]);

    assert!(res.is_ok());

    let jar = get_tip_jar(&svm, &tip_jar);
    assert_eq!(jar.owner, owner.pubkey());
    assert_eq!(jar.total_tips, 0);
    assert_eq!(jar.bump, bump);
}

#[test]
fn test_tip_increases_total_tips() {
    let Some(mut svm) = svm_with_program() else {
        return;
    };

    let owner = Keypair::new();
    let tipper = Keypair::new();
    let tip_amount = 25_000_000;
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();

    let res = send_ix(
        &mut svm,
        tip_ix(&tipper, tip_jar, tip_amount),
        &tipper,
        &[&tipper],
    );

    assert!(res.is_ok());
    assert_eq!(get_tip_jar(&svm, &tip_jar).total_tips, tip_amount);
}

#[test]
fn test_multiple_tips_accumulate_total_tips() {
    let Some(mut svm) = svm_with_program() else {
        return;
    };

    let owner = Keypair::new();
    let first_tipper = Keypair::new();
    let second_tipper = Keypair::new();
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&first_tipper.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&second_tipper.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();
    send_ix(
        &mut svm,
        tip_ix(&first_tipper, tip_jar, 10_000_000),
        &first_tipper,
        &[&first_tipper],
    )
    .unwrap();
    send_ix(
        &mut svm,
        tip_ix(&second_tipper, tip_jar, 15_000_000),
        &second_tipper,
        &[&second_tipper],
    )
    .unwrap();

    assert_eq!(get_tip_jar(&svm, &tip_jar).total_tips, 25_000_000);
}

#[test]
fn test_owner_can_withdraw_available_tips() {
    let Some(mut svm) = svm_with_program() else {
        return;
    };

    let owner = Keypair::new();
    let tipper = Keypair::new();
    let tip_amount = 25_000_000;
    let withdraw_amount = 10_000_000;
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();
    send_ix(
        &mut svm,
        tip_ix(&tipper, tip_jar, tip_amount),
        &tipper,
        &[&tipper],
    )
    .unwrap();

    let owner_before = lamports(&svm, &owner.pubkey());
    let tip_jar_before = lamports(&svm, &tip_jar);

    let res = send_ix(
        &mut svm,
        withdraw_ix(&owner, tip_jar, withdraw_amount),
        &owner,
        &[&owner],
    );

    assert!(res.is_ok());
    assert_eq!(lamports(&svm, &owner.pubkey()), owner_before + withdraw_amount);
    assert_eq!(lamports(&svm, &tip_jar), tip_jar_before - withdraw_amount);
    assert_eq!(get_tip_jar(&svm, &tip_jar).total_tips, tip_amount);
}

#[test]
fn test_cannot_withdraw_more_than_available_tips() {
    let Some(mut svm) = svm_with_program() else {
        return;
    };

    let owner = Keypair::new();
    let tipper = Keypair::new();
    let tip_amount = 10_000_000;
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();
    send_ix(
        &mut svm,
        tip_ix(&tipper, tip_jar, tip_amount),
        &tipper,
        &[&tipper],
    )
    .unwrap();

    let owner_before = lamports(&svm, &owner.pubkey());
    let tip_jar_before = lamports(&svm, &tip_jar);

    let res = send_ix(
        &mut svm,
        withdraw_ix(&owner, tip_jar, tip_amount + 1),
        &owner,
        &[&owner],
    );

    assert!(res.is_err());
    assert_eq!(lamports(&svm, &owner.pubkey()), owner_before);
    assert_eq!(lamports(&svm, &tip_jar), tip_jar_before);
}

#[test]
fn test_zero_amount_tip_and_withdraw_succeed_without_state_change() {
    let Some(mut svm) = svm_with_program() else {
        return;
    };

    let owner = Keypair::new();
    let tipper = Keypair::new();
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();

    let owner_before = lamports(&svm, &owner.pubkey());
    let tip_jar_before = lamports(&svm, &tip_jar);

    assert!(send_ix(&mut svm, tip_ix(&tipper, tip_jar, 0), &tipper, &[&tipper]).is_ok());
    assert!(send_ix(
        &mut svm,
        withdraw_ix(&owner, tip_jar, 0),
        &owner,
        &[&owner],
    )
    .is_ok());

    let jar = get_tip_jar(&svm, &tip_jar);
    assert_eq!(jar.total_tips, 0);
    assert_eq!(lamports(&svm, &owner.pubkey()), owner_before);
    assert_eq!(lamports(&svm, &tip_jar), tip_jar_before);
}

#[test]
fn test_initialize_rejects_wrong_pda() {
    let Some(mut svm) = svm_with_program() else {
        return;
    };

    let owner = Keypair::new();
    let wrong_owner = Keypair::new();
    let (wrong_tip_jar, _) = tip_jar_address(&wrong_owner.pubkey());
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();

    let res = send_ix(
        &mut svm,
        initialize_ix(&owner, wrong_tip_jar),
        &owner,
        &[&owner],
    );

    assert!(res.is_err());
    assert!(svm.get_account(&wrong_tip_jar).is_none());
}

#[test]
fn test_non_owner_cannot_withdraw() {
    let Some(mut svm) = svm_with_program() else {
        return;
    };

    let owner = Keypair::new();
    let tipper = Keypair::new();
    let attacker = Keypair::new();
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&attacker.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();
    send_ix(
        &mut svm,
        tip_ix(&tipper, tip_jar, 25_000_000),
        &tipper,
        &[&tipper],
    )
    .unwrap();

    let res = send_ix(
        &mut svm,
        withdraw_ix(&attacker, tip_jar, 1_000_000),
        &attacker,
        &[&attacker],
    );

    assert!(res.is_err());
}
