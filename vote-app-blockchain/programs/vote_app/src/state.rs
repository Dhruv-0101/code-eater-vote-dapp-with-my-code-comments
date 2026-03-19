use anchor_lang::prelude::*;

// --- TREASURY CONFIGURATION ---
// Is account mein system ki saari main setting store hoti hai.
// Kaun admin hai, kaunsa token use ho raha hai, SOL ka price kya hai, etc.
#[account]
#[derive(InitSpace)]
pub struct TreasuryConfig {
    pub authority: Pubkey, // Admin ka public key (jo SOL nikaal sakta hai)
    pub x_mint: Pubkey,    // Voting ke liye use hone wala token (X Token)
    pub treasury_token_account: Pubkey, // System ki Main Tijori (Vault). Jab koi Proposal banata hai ya Vote dalta hai, toh jo Token Fees wo pay karta hai, wo isi account mein aakar jama (collect) hoti hai.
    // Creator election launch karta hai. Use kuch tokens fee deni padti hai.
    /*
       FEEL POINT: ADMIN KE MAZE (Tokenomics) 🤑
       Bhai, yahan Admin ka double fayda ho raha hai:
       1. Pehle Admin ne tumhe tokens 'Beche' aur tumse SOL le liya.
       2. Ab tum wahi tokens Admin ko 'Fee' ki tarah wapas de rahe ho.

       TOKEN KA LIFECYCLE:
       Tokens 'treasury_token_account' mein jama ho rahe hain. Admin ab:
       - Ya toh inhe naye users ko dobara bech dega (Recycling).
       - Ya inhe 'Burn' kar dega supply kam karne ke liye.
       - Ya inhe rewards ki tarah baant dega.
       In short, ye tokens ab Admin ki property hain!
    */
    pub sol_price: u64, // 1 token purchase karne ke liye kitna SOL lagega
    pub tokens_per_purchase: u64, // Ek baar mein kitne tokens milenge
    pub bump: u8,       // PDA ka bump (security ke liye)
}

// --- VOTER ACCOUNT ---
// Har voter ka ek unique account banta hai.
// Isse confirm hota hai ki ek banda 1 hi baar vote kare.
#[account]
#[derive(InitSpace)]
pub struct Voter {
    pub voter_id: Pubkey,   // Voter ka wallet address
    pub proposal_voted: u8, // Kaunse proposal ID pe vote kiya hai (0 matlab abhi nahi kiya)
}

// --- PROPOSAL ACCOUNT ---
// Jab koi naya proposal (jaise "Kaunsa feature agla hona chahiye?") register hota hai.
#[account]
#[derive(InitSpace)]
pub struct Proposal {
    pub proposal_id: u8,     // Unique ID for this proposal
    pub number_of_votes: u8, // Is proposal ko ab tak kitne votes mile
    pub deadline: i64,       // Kab tak log vote kar sakte hain (Timestamp)
    #[max_len(50)]
    pub proposal_info: String, // Proposal ke baare mein choti si description
    pub authority: Pubkey,   // Jisne ye proposal banaya (Creator)
}

// --- PROPOSAL COUNTER ---
// Ye ek global counter hai jo tracker rakhta hai ki total kitne proposals ban chuke hain.
#[account]
#[derive(InitSpace)]
pub struct ProposalCounter {
    pub authority: Pubkey,  // Counter ka authority
    pub proposal_count: u8, // Agle proposal ke liye ID kya hogi
}

// --- WINNER ACCOUNT ---
// Final results yahan store hote hain.
#[account]
#[derive(InitSpace)]
pub struct Winner {
    pub winning_proposal_id: u8, // Jita hua proposal ID
    pub winning_votes: u8,       // Use kitne votes mile
    #[max_len(50)]
    pub proposal_info: String, // Winner proposal ki info
    pub declared_at: i64,        // Kab winner declare kiya gaya
}
