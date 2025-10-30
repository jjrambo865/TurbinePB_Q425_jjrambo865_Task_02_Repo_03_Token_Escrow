import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { TokenEscrow } from "../target/types/token_escrow";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID, createMint, createAccount, mintTo, getAccount } from "@solana/spl-token";
import { assert } from "chai";

describe("token_escrow", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.TokenEscrow as Program<TokenEscrow>;
  
  let mint: PublicKey;
  let depositorTokenAccount: PublicKey;
  let recipient = Keypair.generate();
  let escrowPda: PublicKey;
  let escrowTokenAccountPda: PublicKey;
  let recipientTokenAccount: PublicKey;

  before(async () => {
    // Airdrop to recipient
    const signature = await provider.connection.requestAirdrop(
      recipient.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(signature);

    // Create mint
    mint = await createMint(
      provider.connection,
      provider.wallet.payer,
      provider.wallet.publicKey,
      null,
      9
    );

    // Create depositor token account
    depositorTokenAccount = await createAccount(
      provider.connection,
      provider.wallet.payer,
      mint,
      provider.wallet.publicKey
    );

    // Mint tokens to depositor
    await mintTo(
      provider.connection,
      provider.wallet.payer,
      mint,
      depositorTokenAccount,
      provider.wallet.publicKey,
      3_000_000_000 // 3000 tokens
    );

    console.log("\n===========================================");
    console.log("🔧 SETUP COMPLETE");
    console.log("===========================================");
    console.log("Mint:", mint.toBase58());
    console.log("Depositor:", provider.wallet.publicKey.toBase58());
    console.log("Recipient:", recipient.publicKey.toBase58());
    console.log("===========================================\n");
  });

  it("Initialize Escrow with Time-Lock Condition", async () => {
    // Get blockchain time from a recent slot
    const slot = await provider.connection.getSlot();
    const blockTime = await provider.connection.getBlockTime(slot);
    const unlockTime = new anchor.BN(blockTime + 30); // 30 seconds from blockchain time

    [escrowPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("escrow"),
        mint.toBuffer(),
        provider.wallet.publicKey.toBuffer(),
        recipient.publicKey.toBuffer()
      ],
      program.programId
    );

    [escrowTokenAccountPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("escrow_token"), escrowPda.toBuffer()],
      program.programId
    );

    const tx = await program.methods
      .initializeEscrow(unlockTime)
      .accounts({
        escrow: escrowPda,
        mint: mint,
        escrowTokenAccount: escrowTokenAccountPda,
        recipient: recipient.publicKey,
        depositor: provider.wallet.publicKey,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .rpc();

    console.log("\n===========================================");
    console.log("📋 ESCROW INITIALIZED");
    console.log("===========================================");
    console.log("Escrow Address:", escrowPda.toBase58());
    console.log("Unlock Condition: Time-lock (30 seconds)");
    console.log("Transaction Hash:", tx);
    console.log("===========================================\n");

    const escrow = await program.account.escrow.fetch(escrowPda);
    assert.equal(escrow.isCompleted, false);
    assert.equal(escrow.amount.toNumber(), 0);
  });

  it("Deposit Tokens to Escrow", async () => {
    const amountToDeposit = new anchor.BN(2_000_000_000); // 2000 tokens

    const tx = await program.methods
      .depositTokens(amountToDeposit)
      .accounts({
        escrow: escrowPda,
        escrowTokenAccount: escrowTokenAccountPda,
        depositorTokenAccount: depositorTokenAccount,
        depositor: provider.wallet.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    console.log("\n===========================================");
    console.log("💰 TOKENS DEPOSITED TO ESCROW");
    console.log("===========================================");
    console.log("Amount: 2000 tokens");
    console.log("Transaction Hash:", tx);
    console.log("===========================================\n");

    const escrow = await program.account.escrow.fetch(escrowPda);
    assert.equal(escrow.amount.toString(), amountToDeposit.toString());
  });

  it("Wait for unlock condition and Complete Escrow", async () => {
    console.log("\n⏳ Waiting for time-lock condition (35 seconds)...\n");
    
    // Wait for 35 seconds to ensure unlock time has passed
    await new Promise(resolve => setTimeout(resolve, 35000));

    [recipientTokenAccount] = PublicKey.findProgramAddressSync(
      [
        recipient.publicKey.toBuffer(),
        TOKEN_PROGRAM_ID.toBuffer(),
        mint.toBuffer(),
      ],
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    const tx = await program.methods
      .completeEscrow()
      .accounts({
        escrow: escrowPda,
        mint: mint,
        escrowTokenAccount: escrowTokenAccountPda,
        recipientTokenAccount: recipientTokenAccount,
        recipient: recipient.publicKey,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
      })
      .signers([recipient])
      .rpc();

    console.log("\n===========================================");
    console.log("✅ ESCROW COMPLETED!");
    console.log("===========================================");
    console.log("Tokens Released to Recipient");
    console.log("Transaction Hash:", tx);
    console.log("===========================================\n");

    const escrow = await program.account.escrow.fetch(escrowPda);
    assert.equal(escrow.isCompleted, true);

    const recipientAccount = await getAccount(provider.connection, recipientTokenAccount);
    assert.equal(recipientAccount.amount.toString(), "2000000000");
  });
});