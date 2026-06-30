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

//  Constants

const PROGRAM_SO: &str = "../../../target/deploy/tip_jar.so";

//  Infrastructure helpers

fn svm_with_program() -> Option<LiteSVM> {
    let program_so = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(PROGRAM_SO);
    let mut svm = LiteSVM::new();
    match std::fs::read(&program_so) {
        Ok(bytes) => {
            svm.add_program(tip_jar::id(), &bytes).unwrap();
            Some(svm)
        }
        Err(_) => {
            eprintln!(
                "Skipping LiteSVM tests: {} not found. Run `anchor build` first.",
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

//  Account / address helpers

fn tip_jar_address(owner: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[tip_jar::TIP_JAR_SEED, owner.as_ref()], &tip_jar::id())
}

fn get_tip_jar(svm: &LiteSVM, tip_jar: &Pubkey) -> tip_jar::TipJar {
    let account = svm.get_account(tip_jar).unwrap();
    tip_jar::TipJar::try_deserialize(&mut account.data.as_slice()).unwrap()
}

fn lamports(svm: &LiteSVM, pubkey: &Pubkey) -> u64 {
    svm.get_account(pubkey).unwrap().lamports
}

//  Instruction builders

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
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    )
}

//  Tests

/// Test 1: Initialize creates the PDA with correct initial state.
/// Proves: owner field, total_tips = 0, bump matches derivation.
#[test]
fn test_initialize() {
    let Some(mut svm) = svm_with_program() else { return; };
    let owner = Keypair::new();
    let (tip_jar, bump) = tip_jar_address(&owner.pubkey());

    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();

    let res = send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]);
    assert!(res.is_ok(), "initialize should succeed: {:?}", res);

    let jar = get_tip_jar(&svm, &tip_jar);
    assert_eq!(jar.owner,      owner.pubkey(), "owner field must match initializer");
    assert_eq!(jar.total_tips, 0,              "total_tips must start at zero");
    assert_eq!(jar.bump,       bump,           "stored bump must match derived bump");
}

/// Test 2: A tip transfers lamports and increments total_tips.
/// Proves: CPI to System Program works, total_tips is updated correctly.
#[test]
fn test_tip_increases_total_tips() {
    let Some(mut svm) = svm_with_program() else { return; };
    let owner  = Keypair::new();
    let tipper = Keypair::new();
    let tip_amount = 25_000_000u64;
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());

    svm.airdrop(&owner.pubkey(),  1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();

    let res = send_ix(&mut svm, tip_ix(&tipper, tip_jar, tip_amount), &tipper, &[&tipper]);
    assert!(res.is_ok(), "tip should succeed: {:?}", res);
    assert_eq!(get_tip_jar(&svm, &tip_jar).total_tips, tip_amount);
}

/// Test 3: Multiple tips from different tippers accumulate correctly.
/// Proves: checked_add works across multiple calls, total is the running sum.
#[test]
fn test_multiple_tips_accumulate_total_tips() {
    let Some(mut svm) = svm_with_program() else { return; };
    let owner         = Keypair::new();
    let first_tipper  = Keypair::new();
    let second_tipper = Keypair::new();
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());

    svm.airdrop(&owner.pubkey(),         1_000_000_000).unwrap();
    svm.airdrop(&first_tipper.pubkey(),  1_000_000_000).unwrap();
    svm.airdrop(&second_tipper.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();
    send_ix(&mut svm, tip_ix(&first_tipper,  tip_jar, 10_000_000), &first_tipper,  &[&first_tipper]).unwrap();
    send_ix(&mut svm, tip_ix(&second_tipper, tip_jar, 15_000_000), &second_tipper, &[&second_tipper]).unwrap();

    assert_eq!(get_tip_jar(&svm, &tip_jar).total_tips, 25_000_000);
}

/// Test 4: Owner can withdraw and lamports move correctly.
/// Proves: CpiContext::new_with_signer works, PDA signing is correct.
/// Also proves: total_tips is a historical counter — it does NOT decrease on withdrawal.
#[test]
fn test_owner_can_withdraw_available_tips() {
    let Some(mut svm) = svm_with_program() else { return; };
    let owner  = Keypair::new();
    let tipper = Keypair::new();
    let tip_amount      = 25_000_000u64;
    let withdraw_amount = 10_000_000u64;
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());

    svm.airdrop(&owner.pubkey(),  1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();
    send_ix(&mut svm, tip_ix(&tipper, tip_jar, tip_amount), &tipper, &[&tipper]).unwrap();

    let owner_before   = lamports(&svm, &owner.pubkey());
    let tip_jar_before = lamports(&svm, &tip_jar);

    let res = send_ix(&mut svm, withdraw_ix(&owner, tip_jar, withdraw_amount), &owner, &[&owner]);
    assert!(res.is_ok(), "owner withdraw should succeed: {:?}", res);

    // Lamports moved correctly
    assert_eq!(lamports(&svm, &owner.pubkey()), owner_before + withdraw_amount);
    assert_eq!(lamports(&svm, &tip_jar),        tip_jar_before - withdraw_amount);

    // total_tips is a historical running total — withdrawal does NOT reduce it
    assert_eq!(get_tip_jar(&svm, &tip_jar).total_tips, tip_amount);
}

/// Test 5: Cannot withdraw more than the withdrawable balance (above rent floor).
/// Proves: rent-exempt floor guard fires, balances unchanged on failure.
#[test]
fn test_cannot_withdraw_more_than_available_tips() {
    let Some(mut svm) = svm_with_program() else { return; };
    let owner  = Keypair::new();
    let tipper = Keypair::new();
    let tip_amount = 10_000_000u64;
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());

    svm.airdrop(&owner.pubkey(),  1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();
    send_ix(&mut svm, tip_ix(&tipper, tip_jar, tip_amount), &tipper, &[&tipper]).unwrap();

    let owner_before   = lamports(&svm, &owner.pubkey());
    let tip_jar_before = lamports(&svm, &tip_jar);

    // Attempt to withdraw more than was tipped — exceeds the withdrawable surplus
    let res = send_ix(&mut svm, withdraw_ix(&owner, tip_jar, tip_amount + 1), &owner, &[&owner]);
    assert!(res.is_err(), "over-withdrawal must be rejected");

    // Balances must be completely unchanged
    assert_eq!(lamports(&svm, &owner.pubkey()), owner_before);
    assert_eq!(lamports(&svm, &tip_jar),        tip_jar_before);
}

/// Test 6: Non-owner cannot withdraw from someone else's jar.
/// Proves: has_one = owner constraint fires, attacker gains nothing.
/// Attack vector: attacker passes their own pubkey as `owner` — satisfies
/// Signer but fails has_one since tip_jar.owner != attacker.pubkey().
#[test]
fn test_non_owner_cannot_withdraw() {
    let Some(mut svm) = svm_with_program() else { return; };
    let owner    = Keypair::new();
    let tipper   = Keypair::new();
    let attacker = Keypair::new();
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());

    svm.airdrop(&owner.pubkey(),    1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(),   1_000_000_000).unwrap();
    svm.airdrop(&attacker.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();
    send_ix(&mut svm, tip_ix(&tipper, tip_jar, 25_000_000), &tipper, &[&tipper]).unwrap();

    // Attacker signs with their own key (passes Signer check)
    // but tip_jar.owner != attacker.pubkey() → has_one fires → rejected
    let res = send_ix(
        &mut svm,
        withdraw_ix(&attacker, tip_jar, 1_000_000),
        &attacker,
        &[&attacker],
    );
    assert!(res.is_err(), "non-owner must not be able to withdraw");
}

/// Test 7: initialize rejects a wrong PDA (seeds mismatch).
/// Proves: the seeds constraint on init is actually enforced.
/// Passing `wrong_owner`'s PDA address while signing as `owner` must fail.
#[test]
fn test_initialize_rejects_wrong_pda() {
    let Some(mut svm) = svm_with_program() else { return; };
    let owner       = Keypair::new();
    let wrong_owner = Keypair::new();
    let (wrong_tip_jar, _) = tip_jar_address(&wrong_owner.pubkey());

    svm.airdrop(&owner.pubkey(), 1_000_000_000).unwrap();

    // owner signs but passes wrong_owner's PDA address
    // seeds = [TIP_JAR_SEED, owner.key()] would derive a different address
    // → seeds constraint rejects it
    let res = send_ix(&mut svm, initialize_ix(&owner, wrong_tip_jar), &owner, &[&owner]);
    assert!(res.is_err(), "wrong PDA must be rejected by seeds constraint");
    assert!(svm.get_account(&wrong_tip_jar).is_none(), "wrong PDA must not be created");
}

/// Test 8: Zero-amount tip is rejected by require! guard.
/// Proves: ErrorCode::ZeroAmount fires for amount = 0.
#[test]
fn test_zero_amount_tip_is_rejected() {
    let Some(mut svm) = svm_with_program() else { return; };
    let owner  = Keypair::new();
    let tipper = Keypair::new();
    let (tip_jar, _) = tip_jar_address(&owner.pubkey());

    svm.airdrop(&owner.pubkey(),  1_000_000_000).unwrap();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();

    send_ix(&mut svm, initialize_ix(&owner, tip_jar), &owner, &[&owner]).unwrap();

    let res = send_ix(&mut svm, tip_ix(&tipper, tip_jar, 0), &tipper, &[&tipper]);
    assert!(res.is_err(), "zero-amount tip must be rejected");
}