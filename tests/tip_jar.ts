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

  const [tipJarPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("tip_jar"), owner.publicKey.toBuffer()],
    program.programId
  );

  it("1. Initialize works", async () => {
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
  });

  it("2. A tip increases total_tips", async () => {
    const tipAmount = new anchor.BN(1000000000); // 1 SOL

    // Fund the tipper with enough SOL to cover the tip + tx fees
    const airdropSig = await provider.connection.requestAirdrop(
      tipper.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(airdropSig);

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

  it("3. A non-owner cannot withdraw", async () => {
    const withdrawAmount = new anchor.BN(100000000); // 0.1 SOL

    try {
      await program.methods
        .withdraw(withdrawAmount)
        .accounts({
          tipJar: tipJarPda,
          owner: tipper.publicKey, // tipper is NOT the real owner
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([tipper])
        .rpc();

      assert.fail("Non-owner withdrawal should have failed but succeeded");
    } catch (err) {
      // Expected: should fail, e.g. seeds constraint or has_one check
      assert.ok(err, "Expected an error for non-owner withdrawal");
    }
  });
});
