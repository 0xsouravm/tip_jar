use {
    anchor_lang::{solana_program::instruction::Instruction, InstructionData, ToAccountMetas},
    litesvm::LiteSVM,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_keypair::Keypair,
    solana_transaction::versioned::VersionedTransaction,
};

#[test]
fn test_tip() {
    let program_id = tip_jar::id();
    let owner = Keypair::new();
    let tipper = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/tip_jar.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();

    let (tip_jar, _bump) = anchor_lang::prelude::Pubkey::find_program_address(
        &[b"tip_jar", owner.pubkey().as_ref()],
        &program_id,
    );

    // First initialize
    let init_ix = Instruction::new_with_bytes(
        program_id,
        &tip_jar::instruction::Initialize {}.data(),
        tip_jar::accounts::Initialize {
            owner: owner.pubkey(),
            tip_jar,
            system_program: anchor_lang::solana_program::system_program::ID,
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[init_ix], Some(&owner.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&owner]).unwrap();
    svm.send_transaction(tx).unwrap();

    // Now tip
    let tip_ix = Instruction::new_with_bytes(
        program_id,
        &tip_jar::instruction::Tip { amount: 100_000 }.data(),
        tip_jar::accounts::Tip {
            tipper: tipper.pubkey(),
            tip_jar,
            system_program: anchor_lang::solana_program::system_program::ID,
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[tip_ix], Some(&tipper.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&tipper]).unwrap();

    let res = svm.send_transaction(tx);
    assert!(res.is_ok());
}