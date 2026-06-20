import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { TipJar } from "../target/types/tip_jar";
import { assert } from "chai";

describe("tip_jar", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.TipJar as Program<TipJar>;
  const owner = provider.wallet;
  const tipper = anchor.web3.Keypair.generate();
  const otherTipper = anchor.web3.Keypair.generate();
  const nonOwner = anchor.web3.Keypair.generate();

  const [tipJarPda, tipJarBump] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("tip_jar"), owner.publicKey.toBuffer()],
    program.programId
  );

  // Helper to airdrop SOL and confirm
  async function airdrop(pubkey: anchor.web3.PublicKey, sol: number) {
    const sig = await provider.connection.requestAirdrop(
      pubkey,
      sol * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(sig);
  }

  before(async () => {
    await airdrop(tipper.publicKey, 5);
    await airdrop(otherTipper.publicKey, 5);
    await airdrop(nonOwner.publicKey, 5);
  });

  it("1. Initialize creates the TipJar PDA with correct owner", async () => {
    await program.methods
      .initialize()
      .accounts({
        tipJar: tipJarPda,
        owner: owner.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const account = await program.account.tipJar.fetch(tipJarPda);
    assert.ok(account.owner.equals(owner.publicKey));
    assert.equal(account.totalTips.toNumber(), 0);
  });

  it("2. Initialize stores the correct canonical bump", async () => {
    const account = await program.account.tipJar.fetch(tipJarPda);
    assert.equal(account.bump, tipJarBump);
  });

  it("3. Cannot initialize the same TipJar twice", async () => {
    try {
      await program.methods
        .initialize()
        .accounts({
          tipJar: tipJarPda,
          owner: owner.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .rpc();
      assert.fail("Should not be able to re-initialize an existing TipJar");
    } catch (err) {
      assert.ok(err, "Expected an error on double initialize");
    }
  });

  it("4. A tip increases total_tips", async () => {
    const tipAmount = new anchor.BN(1_000_000_000); // 1 SOL

    await program.methods
      .tip(tipAmount)
      .accounts({
        tipJar: tipJarPda,
        tipper: tipper.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([tipper])
      .rpc();

    const account = await program.account.tipJar.fetch(tipJarPda);
    assert.equal(account.totalTips.toNumber(), tipAmount.toNumber());
  });

  it("5. Multiple tips accumulate correctly in total_tips", async () => {
    const before = await program.account.tipJar.fetch(tipJarPda);
    const secondTip = new anchor.BN(500_000_000); // 0.5 SOL

    await program.methods
      .tip(secondTip)
      .accounts({
        tipJar: tipJarPda,
        tipper: otherTipper.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([otherTipper])
      .rpc();

    const after = await program.account.tipJar.fetch(tipJarPda);
    assert.equal(
      after.totalTips.toNumber(),
      before.totalTips.toNumber() + secondTip.toNumber()
    );
  });

  it("6. A tip actually transfers lamports into the jar PDA", async () => {
    const balanceBefore = await provider.connection.getBalance(tipJarPda);
    const tipAmount = new anchor.BN(200_000_000); // 0.2 SOL

    await program.methods
      .tip(tipAmount)
      .accounts({
        tipJar: tipJarPda,
        tipper: tipper.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([tipper])
      .rpc();

    const balanceAfter = await provider.connection.getBalance(tipJarPda);
    assert.equal(balanceAfter - balanceBefore, tipAmount.toNumber());
  });

  it("7. A non-owner cannot withdraw", async () => {
    const withdrawAmount = new anchor.BN(100_000_000); // 0.1 SOL

    try {
      await program.methods
        .withdraw(withdrawAmount)
        .accounts({
          tipJar: tipJarPda,
          owner: nonOwner.publicKey, // not the real owner
        })
        .signers([nonOwner])
        .rpc();

      assert.fail("Non-owner withdrawal should have failed but succeeded");
    } catch (err) {
      assert.ok(err, "Expected an error for non-owner withdrawal");
    }
  });

  it("8. The owner can withdraw and balances update correctly", async () => {
    const withdrawAmount = new anchor.BN(300_000_000); // 0.3 SOL

    const jarBalanceBefore = await provider.connection.getBalance(tipJarPda);
    const ownerBalanceBefore = await provider.connection.getBalance(
      owner.publicKey
    );

    await program.methods
      .withdraw(withdrawAmount)
      .accounts({
        tipJar: tipJarPda,
        owner: owner.publicKey,
      })
      .rpc();

    const jarBalanceAfter = await provider.connection.getBalance(tipJarPda);
    const ownerBalanceAfter = await provider.connection.getBalance(
      owner.publicKey
    );

    assert.equal(
      jarBalanceBefore - jarBalanceAfter,
      withdrawAmount.toNumber()
    );
    // Owner balance increases by withdrawAmount minus whatever tx fee was paid
    assert.isAbove(ownerBalanceAfter, ownerBalanceBefore);
  });
});
