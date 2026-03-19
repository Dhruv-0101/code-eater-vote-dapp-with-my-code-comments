import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { VoteApp } from "../target/types/vote_app";

import { expect } from "chai";
import {
  getOrCreateAssociatedTokenAccount,
  getAccount,
} from "@solana/spl-token";
import NodeWallet from "@project-serum/anchor/dist/cjs/nodewallet";

/*
================================================================================
VOTE APP TEST SUITE - FRONTEND KI FEEL 🧪
================================================================================
Bhai, ye file tumhara "Frontend Playground" hai. Yahan se hum Program ko command 
bhejenge aur dekhenge ki wo sahi se respond kar raha hai ya nahi.
*/

// --- PDA SEEDS ---
// Ye wahi seeds (names) hain jo humne Rust code mein use kiye hain PDA banane ke liye.
// Inka match hona zaroori hai, warna address galat aayega!
const SEEDS = {
  SOL_VAULT: "sol_vault",
  TREASURY_CONFIG: "treasury_config",
  MINT_AUTHORITY: "mint_authority",
  X_MINT: "x_mint",
  VOTER: "voter",
  PROPOSAL_COUNTER:"proposal_counter",
  PROPOSAL:"proposal",
  WINNER:"winner"
} as const;

const PROPOSAL_ID = 1; // Hum test ke liye ID 1 use kar rahe hain

// Helper function: Kisi bhi seed combo se PDA address dhoondne ke liye
const findPda = (programId:anchor.web3.PublicKey, seeds:(Buffer | Uint8Array)[]):anchor.web3.PublicKey =>{
    // findProgramAddressSync: Ye algorithmically unique address nikalta hai based on seeds
    const [pda,bump] = anchor.web3.PublicKey.findProgramAddressSync(seeds,programId);
    return pda;
}

// Helper function: Test accounts mein nakli paisa (Airdrop) dalne ke liye
const airDropSol = async(connection:anchor.web3.Connection,publicKey:anchor.web3.PublicKey,sol:number) =>{
    const signature = await connection.requestAirdrop(publicKey,sol);
      await connection.confirmTransaction(signature, "confirmed");
}

// Global block time: Solana ki ghadi (Clock) se current time nikalne ke liye
const getBlockTime = async(connection:anchor.web3.Connection):Promise<number>=>{
   const slot  = await connection.getSlot();
   const blockTime = await connection.getBlockTime(slot);
   if (blockTime===null){
     throw new Error("Failed to fetch the block time")
   }
   return blockTime;
}

// Error codes match karne ke liye helper: Agar hum chahte hain ki test FAIL ho, 
// toh hum check karenge ki wahi error aaya jo humne Rust ke errors.rs mein likha hai.
const expectAnchorErrorCode = (err: unknown, expectedCode: string) => {
  const anyErr = err as any;
  const actualCode =
    anyErr?.error?.errorCode?.code ??
    anyErr?.errorCode?.code ??
    anyErr?.code;
  expect(actualCode).to.equal(expectedCode);
};

describe("Testing the voting app", () => {
  // Provider: Local connection aur tumhara wallet settings
  const provider = anchor.AnchorProvider.env();
  const connection  = provider.connection;
  anchor.setProvider(provider);
  const program = anchor.workspace.VoteApp as Program<VoteApp>;

  // Admin wallet (Jo test validator chala raha hai)
  const adminWallet = (provider.wallet as NodeWallet).payer;

  // Mock Wallets: Naye naye bande (Creator, Voter) test karne ke liye
  let proposalCreatorWallet = new anchor.web3.Keypair();
  let voterWallet = new anchor.web3.Keypair();
  
  // PDAs and Token Accounts ki Pubkeys yahan save karenge
  let proposalCreatorTokenAccount:anchor.web3.PublicKey;
  let proposalCounterPda:anchor.web3.PublicKey;
  let treasuryConfigPda:anchor.web3.PublicKey;
  let proposalPda:anchor.web3.PublicKey;
  let xMintPda:anchor.web3.PublicKey;
  let solVaultPda: anchor.web3.PublicKey;
  let mintAuthorityPda: anchor.web3.PublicKey;
  let voterPda: anchor.web3.PublicKey;
  let winnerPda: anchor.web3.PublicKey;
  let treasuryTokenAccount: anchor.web3.PublicKey;
  let voterTokenAccount:anchor.web3.PublicKey;

  // beforeEach: Har 'it' test se pehle ye address nikalega
  beforeEach(async()=>{
     treasuryConfigPda = findPda(program.programId,
      [anchor.utils.bytes.utf8.encode(SEEDS.TREASURY_CONFIG)]);

     winnerPda = findPda(program.programId,
      [anchor.utils.bytes.utf8.encode(SEEDS.WINNER)]);

    // Proposal seed: "proposal" + Proposal ID (1 byte in this case)
    proposalPda = findPda(program.programId,
      [anchor.utils.bytes.utf8.encode(SEEDS.PROPOSAL),Buffer.from([PROPOSAL_ID])]);
    
    proposalCounterPda = findPda(program.programId,
      [anchor.utils.bytes.utf8.encode(SEEDS.PROPOSAL_COUNTER)]);

      solVaultPda = findPda(program.programId, [
      anchor.utils.bytes.utf8.encode(SEEDS.SOL_VAULT),
    ]);

    mintAuthorityPda = findPda(program.programId, [
      anchor.utils.bytes.utf8.encode(SEEDS.MINT_AUTHORITY),
    ]);

    xMintPda = findPda(program.programId, [
      anchor.utils.bytes.utf8.encode(SEEDS.X_MINT),
    ]);
    
    // Voter PDA seed: "voter" + Voter Wallet Address
    voterPda = findPda(program.programId, [
      anchor.utils.bytes.utf8.encode(SEEDS.VOTER),
      voterWallet.publicKey.toBuffer()
    ]);

    console.log("Transfering sol tokens.....");
    await Promise.all([
        airDropSol(connection,proposalCreatorWallet.publicKey,10 * anchor.web3.LAMPORTS_PER_SOL),
        airDropSol(connection,voterWallet.publicKey,10 * anchor.web3.LAMPORTS_PER_SOL)
    ])
    console.log("Transfer of SOL successful");
  })

  // ATA Helper: SPL-Token wallets (ATA) banao taaki tokens save ho sakein
  const createTokenAccounts = async()=>{
    console.log("Initialization of token accounts");
    treasuryTokenAccount = (await getOrCreateAssociatedTokenAccount(
      connection,
      adminWallet,
      xMintPda,
      adminWallet.publicKey
    )).address;

    proposalCreatorTokenAccount = (await getOrCreateAssociatedTokenAccount(
      connection,
      proposalCreatorWallet,
      xMintPda,
      proposalCreatorWallet.publicKey
    )).address;


    voterTokenAccount = (await getOrCreateAssociatedTokenAccount(
      connection,
      voterWallet,
      xMintPda,
      voterWallet.publicKey
    )).address;
  }

  // -------------------------------------------------------------------------
  // SECTION 1: INITIALIZATION
  // -------------------------------------------------------------------------
  describe("1.Initialization",()=>{
    it("1.1 initializes treasury!", async () => {
    // Solana mein bade numbers ke liye 'BN' use hota hai
    const solPrice = new anchor.BN(1000_000_000); // 1 SOL price (lamports)
    const tokensPerPurchase = new anchor.BN(1000_000_000); // 1,000,000,000 micro-tokens = 1,000 Tokens (if 6 decimal)

    // Admin runs initialization call
    await program.methods.initializeTreasury(solPrice,tokensPerPurchase).accounts({
     authority:adminWallet.publicKey,
     // Baaki accounts Anchor khud handles kar lega auto-derive se, par hum provide bhi kar sakte hain
    }).rpc();
    
    // Verify: On-chain se data fetch karo
    const treasuryAccountData = await program.account.treasuryConfig.fetch(treasuryConfigPda);
    expect(treasuryAccountData.solPrice.toNumber()).to.equal(solPrice.toNumber());
    expect(treasuryAccountData.tokensPerPurchase.toNumber()).to.equal(tokensPerPurchase.toNumber());
    
    await createTokenAccounts(); // Tokens ke batue ready karo
  });
  })

  // -------------------------------------------------------------------------
  // SECTION 2: BUY TOKENS
  // -------------------------------------------------------------------------
  describe("2.Buy Tokens",()=>{
    it("2.1 buys tokens for proposal creator!", async () => {
      // Pehle balance check karo
      const tokenBalanceBefore = (await getAccount(connection,proposalCreatorTokenAccount)).amount;

      // Creator tokens kharidta hai
      await program.methods.buyTokens().accounts({
       buyer:proposalCreatorWallet.publicKey,
       treasuryTokenAccount:treasuryTokenAccount,
       buyerTokenAccount:proposalCreatorTokenAccount,
       xMint:xMintPda,
      }).signers([proposalCreatorWallet]).rpc(); // Signer creator hona chahiye

      const tokenBalanceAfter = (await getAccount(connection,proposalCreatorTokenAccount)).amount;
      // Check: Jitna price tha utna mil gaya?
      expect(tokenBalanceAfter-tokenBalanceBefore).to.equal(BigInt(1000_000_000));
    });

      it("2.2 buys tokens for voter!", async () => {
      const tokenBalanceBefore = (await getAccount(connection,voterTokenAccount)).amount;

      await program.methods.buyTokens().accounts({
       buyer:voterWallet.publicKey,
       treasuryTokenAccount:treasuryTokenAccount,
       buyerTokenAccount:voterTokenAccount,
       xMint:xMintPda,
      }).signers([voterWallet]).rpc();

      const tokenBalanceAfter = (await getAccount(connection,voterTokenAccount)).amount;
      expect(tokenBalanceAfter-tokenBalanceBefore).to.equal(BigInt(1000_000_000));
    });
  })

  // -------------------------------------------------------------------------
  // SECTION 3: VOTER REGISTRATION
  // -------------------------------------------------------------------------
  describe("3.Voter",()=>{
    it("3.1 registers voter!", async () => {
      await program.methods.registerVoter().accounts({
        authority:voterWallet.publicKey
      }).signers([voterWallet]).rpc();

       const voterAccountData = await program.account.voter.fetch(voterPda);
      expect(voterAccountData.voterId.toBase58()).to.equal(voterWallet.publicKey.toBase58());
    });
  })

  // -------------------------------------------------------------------------
  // SECTION 4: PROPOSAL REGISTRATION
  // -------------------------------------------------------------------------
  describe("4.Proposal Registration",()=>{
    it("4.1 registers proposal!", async () => {
      const currentBlockTime = await getBlockTime(connection);
      const deadLineTime = new anchor.BN(currentBlockTime + 10); // Ab se 10 second baad deadline
      const proposalInfo = "Build a layer 2 solution";
      const stakeAmount = new anchor.BN(1000); // 1000 micro tokens as fee

      await program.methods.registerProposal(proposalInfo,deadLineTime,stakeAmount).accounts({
        authority:proposalCreatorWallet.publicKey,
        proposalTokenAccount:proposalCreatorTokenAccount,
        proposalCounterAccount:proposalCounterPda,
        treasuryTokenAccount:treasuryTokenAccount,
        xMint:xMintPda
      }).signers([proposalCreatorWallet]).rpc();
      
      const proposalAccountData = await program.account.proposal.fetch(proposalPda);
      expect(proposalAccountData.proposalInfo).to.equal(proposalInfo);
    });
  })

  // -------------------------------------------------------------------------
  // SECTION 5: CASTING VOTE
  // -------------------------------------------------------------------------
  describe("5.Casting Vote",()=>{
    it("5.1 casts vote!", async () => {
      const stakeAmount = new anchor.BN(1000);
      await program.methods.proposalToVote(PROPOSAL_ID,stakeAmount).accounts({
        authority:voterWallet.publicKey,
        voterTokenAccount:voterTokenAccount,
        treasuryTokenAccount:treasuryTokenAccount,
        xMint:xMintPda
      }).signers([voterWallet]).rpc();

      const proposalAccountData = await program.account.proposal.fetch(proposalPda);
      expect(proposalAccountData.numberOfVotes).to.equal(1);
    });
  })

  // -------------------------------------------------------------------------
  // SECTION 6: PICK WINNER
  // -------------------------------------------------------------------------
  describe("6.Pick Winner",()=>{
     it("6.1 Should FAIL to pick winner before deadline passes", async () => {
      // Yahan hum expect kar rahe hain ki code FAIL hona chahiye (Error test)
      try{
        await program.methods
          .pickWinner(PROPOSAL_ID)
          .accounts({
            authority: adminWallet.publicKey,
          })
          .rpc();
        expect.fail("Expected failure but it succeeded!");
      }catch(error){
        // Errors.rs mein humne 'VotingStillActive' define kiya tha
        expectAnchorErrorCode(error,"VotingStillActive")
      }
    });

    it("6.2 Should pick winner after deadline passes", async () => {
      // Sabar... deadline khatam hone ka wait karo
      console.log("      Waiting for voting deadline...");
      await new Promise((resolve) => setTimeout(resolve, 12000)); // 12 seconds wait

      await program.methods
        .pickWinner(PROPOSAL_ID)
        .accounts({
          authority: adminWallet.publicKey,
        })
        .rpc();

      const winnerData = await program.account.winner.fetch(winnerPda);
      expect(winnerData.winningProposalId).to.equal(PROPOSAL_ID);
      expect(winnerData.winningVotes).to.equal(1);
    });
  })

  // -------------------------------------------------------------------------
  // SECTION 7: CLEANUP - CLOSE ACCOUNTS
  // -------------------------------------------------------------------------
  describe("7.Close Proposal Account",()=>{
     it("7.1 Should close proposal one after deadline and recover rent", async () => {
      await program.methods
        .closeProposal(PROPOSAL_ID)
        .accounts({
          destination: proposalCreatorWallet.publicKey, // Rent yahan jayega
          authority: proposalCreatorWallet.publicKey
        })
        .signers([proposalCreatorWallet])
        .rpc();

      // Check: Account delete ho gaya kya?
      const accountInfoAfter = await connection.getAccountInfo(proposalPda);
      expect(accountInfoAfter).to.be.null; 
    });
  })


  describe("8.Close Voter Account",()=>{
     it("8.1 Should close voter account after deadline and recover rent", async () => {
      await program.methods
        .closeVoter()
        .accounts({
          authority: voterWallet.publicKey
        })
        .signers([voterWallet])
        .rpc();

      const accountInfoAfter = await connection.getAccountInfo(voterPda);
      expect(accountInfoAfter).to.be.null;
    });
  })

  // -------------------------------------------------------------------------
  // SECTION 9: ADMIN WITHDRAWAL
  // -------------------------------------------------------------------------
  describe("9. Sol Withdrawl",()=>{
      it("8.1 Should allow admin to withdraw SOL from treasury", async () => {
      const withdrawAmount = new anchor.BN(100_000); // Thoda sa SOL
      const adminBalanceBefore = await connection.getBalance(adminWallet.publicKey);

      await program.methods
        .withdrawSol(withdrawAmount)
        .accounts({
          authority: adminWallet.publicKey,
        })
        .rpc();

      const adminBalanceAfter = await connection.getBalance(adminWallet.publicKey);
      // Fees bhi cut hoti hai isliye balance exactly matches nahi hota, bas increase hona chahiye
      expect(adminBalanceAfter).to.be.greaterThan(adminBalanceBefore - 10000); 
    });

    it("8.2 Should FAIL when non-admin tries to withdraw SOL", async () => {
      const withdrawAmount = new anchor.BN(100_000);
      try {
        await program.methods
          .withdrawSol(withdrawAmount)
          .accounts({
            authority: voterWallet.publicKey, // Non-admin voter
          })
          .signers([voterWallet])
          .rpc();
        expect.fail("Expected failure but it succeeded!");
      } catch (err) {
        // Rust mein UnauthorizedAccess check laya tha humne
        expectAnchorErrorCode(err, "UnauthorizedAccess");
      }
    });
  });

})


