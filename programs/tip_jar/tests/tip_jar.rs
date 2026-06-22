use {
    anchor_lang::{
        prelude::*,
        AccountDeserialize,
        solana_program::{instruction::Instruction, system_program},
        InstructionData,
        ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

fn svm_with_program() -> LiteSVM {
    let program_id = tip_jar::id();
    let bytes = include_bytes!("../../../target/deploy/tip_jar.so");

    let mut svm = LiteSVM::new();
    svm.add_program(program_id, bytes).unwrap();

    svm
}

fn send_ix(
    svm: &mut LiteSVM,
    payer: &Keypair,
    instruction: Instruction,
) {
    let blockhash = svm.latest_blockhash();

    let msg = Message::new_with_blockhash(
        &[instruction],
        Some(&payer.pubkey()),
        &blockhash,
    );

    let tx = VersionedTransaction::try_new(
        VersionedMessage::Legacy(msg),
        &[payer],
    )
    .unwrap();

    let result = svm.send_transaction(tx);

    assert!(
        result.is_ok(),
        "Transaction failed: {:?}",
        result.err()
    );
}

fn tip_jar_address(owner: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            tip_jar::SEED,
            owner.as_ref(),
        ],
        &tip_jar::id(),
    )
}

fn initialize_tip_jar(
    svm: &mut LiteSVM,
    owner: &Keypair,
) -> Pubkey {
    svm.airdrop(&owner.pubkey(), 1_000_000_000)
        .unwrap();

    let (tip_jar, _) = tip_jar_address(&owner.pubkey());

    let ix = Instruction::new_with_bytes(
        tip_jar::id(),
        &tip_jar::instruction::Initialize {}.data(),
        tip_jar::accounts::Initialize {
            tip_jar,
            owner: owner.pubkey(),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    send_ix(svm, owner, ix);

    tip_jar
}

fn tip_ix(
    tipper: &Pubkey,
    tip_jar: Pubkey,
    amount: u64,
) -> Instruction {
    Instruction::new_with_bytes(
        tip_jar::id(),
        &tip_jar::instruction::Tip { amount }.data(),
        tip_jar::accounts::Tip {
            tipper: *tipper,
            tip_jar,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    )
}

fn withdraw_ix(
    owner: &Pubkey,
    tip_jar: Pubkey,
    amount: u64,
) -> Instruction {
    Instruction::new_with_bytes(
        tip_jar::id(),
        &tip_jar::instruction::Withdraw { amount }.data(),
        tip_jar::accounts::Withdraw {
            tip_jar,
            owner: *owner,
        }
        .to_account_metas(None),
    )
}

fn get_tip_jar(
    svm: &LiteSVM,
    tip_jar: Pubkey,
) -> tip_jar::TipJar {
    let account = svm
        .get_account(&tip_jar)
        .expect("Tip jar account not found");

    tip_jar::TipJar::try_deserialize(
        &mut account.data.as_slice(),
    )
    .unwrap()
}

#[test]
fn test_initialize() {
    let mut svm = svm_with_program();

    let owner = Keypair::new();

    initialize_tip_jar(&mut svm, &owner);
}

#[test]
fn test_tip() {
    let mut svm = svm_with_program();

    let owner = Keypair::new();
    let tipper = Keypair::new();

    let tip_jar = initialize_tip_jar(&mut svm, &owner);

    svm.airdrop(&tipper.pubkey(), 1_000_000_000)
        .unwrap();

    let ix = tip_ix(
        &tipper.pubkey(),
        tip_jar,
        1_000,
    );

    send_ix(&mut svm, &tipper, ix);

    let account = get_tip_jar(&svm, tip_jar);

    assert_eq!(account.total_tips, 1_000);
}

#[test]
fn test_non_owner_withdraw() {
    let mut svm = svm_with_program();

    let owner = Keypair::new();
    let tipper = Keypair::new();
    let attacker = Keypair::new();

    let tip_jar = initialize_tip_jar(&mut svm, &owner);

    svm.airdrop(&tipper.pubkey(), 1_000_000_000)
        .unwrap();

    svm.airdrop(&attacker.pubkey(), 1_000_000_000)
        .unwrap();

    // Put some lamports into the tip jar
    let tip = tip_ix(
        &tipper.pubkey(),
        tip_jar,
        1_000,
    );

    send_ix(&mut svm, &tipper, tip);

    // Attacker tries to withdraw
    let withdraw = withdraw_ix(
        &attacker.pubkey(),
        tip_jar,
        500,
    );

    let blockhash = svm.latest_blockhash();

    let msg = Message::new_with_blockhash(
        &[withdraw],
        Some(&attacker.pubkey()),
        &blockhash,
    );

    let tx = VersionedTransaction::try_new(
        VersionedMessage::Legacy(msg),
        &[&attacker],
    )
    .unwrap();

    let result = svm.send_transaction(tx);

    assert!(
        result.is_err(),
        "Non-owner should not be able to withdraw"
    );
}
