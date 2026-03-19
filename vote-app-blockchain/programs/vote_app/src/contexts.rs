use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::*;
use anchor_spl::{associated_token::AssociatedToken, token::{Mint, Token, TokenAccount}};

// =============================================================================
// 1. INITIALIZE TREASURY - System ki Buniyaad (Dukan ka Setup)
// =============================================================================
// Ye structure Solana ko batata hai ki jab hum 'initialize_treasury' function 
// chalayenge, toh humein kaun-kaun se virtual 'Ghar' (Accounts) chahiye honge.
#[derive(Accounts)]
pub struct InitializeTreasury<'info> {
    
    // Admin ka wallet - Ye banda hi saare naye accounts ke liye Rent (SOL) pay karega.
    #[account(mut)]
    pub authority:Signer<'info>, 

    // TREASURY CONFIG ACCOUNT: Isme hum system ki saari setting save karenge.
    // 'init' = Naya account bana rahe hain.
    // 'payer' = Rent paise ka bill 'authority' ko jayega.
    // 'space' = Hard drive pe kitni jagah chahiye (8 bytes Anchor ka discriminator + Data size).
    // 'seeds' = Is account ka Unique Name (PDA address generator).
    /* 
       FEEL POINT: BUMP KYA HAI? (The Dhaka 👊)
       Solana mein PDA address Curve ke bahar hona chahiye. Kabhi-kabhi seeds se address 
       curve par aa jata hai. Toh hum ek extra number (Bump) add karte hain (255, 254...) 
       taaki address curve se niche 'gir' jaye (Off-curve). 
       Jo pehla number kaam kar jaye, wo 'Bump' hai!
    */
     /* 
       FEEL POINT: SEEDS AUR BUMP KA KHEL 🎮
       1. [Seeds + Bump] ➔ Asli PDA! (Program control karega, formula se address aayega).
       2. [Only Seeds]   ➔ Error! (Address curve se niche girane ke liye Bump zaroori hai).
       3. [No Seeds/No Bump] ➔ Regular Account (Jaise Admin ka wallet, jiske liye Keypair chahiye).
       
       Conclusion: Program controlled "Personal Locker" chahiye toh dono zaroori hain!
    */
    #[account(
        init,
        payer=authority,
        space = 8 + TreasuryConfig::INIT_SPACE,
        seeds=[b"treasury_config"],
        bump
    )]
    pub treasury_config_account:Account<'info,TreasuryConfig>, 
    
    // X MINT: Humara apna naya Custom Token! 
    // Iska address hum 'x_mint' seed se nikalenge.
    #[account(
        init,
        payer=authority,
        mint::authority=mint_authority, // Is token ko sirf 'mint_authority' PDA hi naye tokens mein bana (mint) sakta hai.
        mint::decimals = 6,             // 1 Token = 1,000,000 micro-tokens
        seeds=[b"x_mint"],
        bump
    )]
    pub x_mint:Account<'info,Mint>, 
    
    // TREASURY TOKEN ACCOUNT: Admin ka wo batua (Wallet) jahan system ki kamayi (Fees) as a token collect hogi.
    // Isse 'ATA' (Associated Token Account) kehte hain.
    /* 
       FEEL POINT: ATA MEIN SEEDS/BUMP KYUN NAHI? 🤔
       Upar ke 2 accounts (Config aur Mint) 'Custom PDAs' hain, isliye humne 
       unka naam (Seeds) khud rakha. 
       
       Lekin ye 'treasury_token_account' ek STANDARD account hai (ATA). 
       Solana mein ATA ka address nikalne ka formula fix hota hai: 
       [Authority + Token Program + Mint]. 
       
       Kyuki formula fix hai, isliye Anchor ko humein alag se 'seeds' batane 
       ki zaroorat nahi padti. Anchor parde ke piche khud formula laga kar 
       address nikaal leta hai! 

       ---
       NAYA ADDITION: ATA BANANE KI "INGREDIENTS" LIST 📋
       Anchor mein 'init' ATA ke liye ye 3 cheezein bhejni MANDATORY hain:
       1. associated_token::mint      ➔ Batua kis token ke liye hai?
       2. associated_token::authority ➔ Batue ka asli malik kaun hai?
       3. Programs (Lekin ye niche Context ke ander define hote hain).
    */
    #[account(
        init,
        payer=authority,
        associated_token::mint = x_mint,
        associated_token::authority = authority,
    )]
    pub treasury_token_account:Account<'info,TokenAccount>, 


    // PROPOSAL COUNTER: Ek global account jo tracker rakhta hai ki total kitne proposals ban chuke hain.
    #[account(
        init,
        payer=authority,
        space = 8 + ProposalCounter::INIT_SPACE,
        seeds=[b"proposal_counter"],
        bump
    )]
    pub proposal_counter_account:Account<'info,ProposalCounter>, 


    // SOL VAULT: Ye ek "Tijori" (Piggy Bank) hai. Jab log tokens kharedenge, unka SOL isi PDA account mein aakar safe rahega.
    /* 
       FEEL POINT: DESERIALIZATION KA PANGA (🧱 -> 📦)
       1. Deserialization kya hai? 
          Blockchain pe data 0s aur 1s (Bytes) mein hota hai. Bytes ko wapas Rust ke struct mein badalna
          taaki hum usey 'account.data' karke padh sakein, usey Deserialization kehte hain.
       
       2. Account<'info, T> vs AccountInfo<'info>
          - Account<'info, Proposal>: Anchor ko bolta hai ke dabba kholo aur chit padho (Deserialize karo).
          - AccountInfo<'info>: Anchor ko bolta hai bas address aur balance (Lamports) batao, dabba 
            kholne (Deserialize) ki zaroorat nahi hai.
       
       3. sol_vault ke liye AccountInfo kyun? 
          Ye sirf ek "Gullak" hai jisme SOL jama hoga. Iske ander humne koi ID ya Name save nahi kiya
          (KHALI dabba hai). Jab data hi nahi hai, toh dabba khol ke (Deserialize) kya milega? Kuch nahi! 
          Isliye direct AccountInfo use kiya taaki rent bache aur kaam asaan ho jaye.

       ---
       NAYA ADDITION: SOL VAULT vs TREASURY 🤔
       - sol_vault: Isme sirf SOL jama hota hai (Jab log tokens kharidte hain). Iska kaam hai Admin ki kamayi (Cash) rakhna.
       - treasury_token_account: Isme sirf X-TOKENS jama hote hain (Fees ki tarah). Iska kaam hai program ke tokens wapas collect karna.
       
       Matalb: Ek mein 'Cash' (SOL) hai aur ek mein 'Points' (Tokens). Mix nahi honge!
    */
    /// CHECK: Ye sirf ek PDA hai jo SOL hold karega. 
    #[account(mut,seeds=[b"sol_vault"],bump)]
    pub sol_vault:AccountInfo<'info>, 

    // MINT AUTHORITY: Ye "Chaabi" (PDA) hai. Sirf iske paas power hai X-Tokens banane ki.
    /// CHECK: Ye ek Signature-less PDA hai jo authority ka kaam karega.
     #[account(seeds=[b"mint_authority"],bump)]
    pub mint_authority:AccountInfo<'info>, 

    // Solana ke standard programs - Inke bina hum token ya data manipulation nahi kar sakte.
    pub token_program:Program<'info,Token>,
    pub associated_token_program:Program<'info,AssociatedToken>,
    pub system_program:Program<'info,System>
}

// =============================================================================
// 2. BUY TOKENS - User SOL dekar Token kharidta hai
// =============================================================================
#[derive(Accounts)]
pub struct BuyTokens<'info> {
    
    // Config uthao taaki pata chale token ka rate kya hai.
   #[account(
        seeds=[b"treasury_config"],
        bump,
        constraint=treasury_config_account.x_mint == x_mint.key() @ VoteError::InvalidMint
    )]
    pub treasury_config_account:Account<'info,TreasuryConfig>,
    
    // Jahan buyer ke SOL jayenge.
    /// CHECK: Validated via seeds.
    #[account(mut,seeds=[b"sol_vault"],bump = treasury_config_account.bump)]
    pub sol_vault:AccountInfo<'info>, 


    // NOTE: Ye account yahan technically 'FALTU' hai. 
    // Iska logic mein koi use nahi ho raha kyunki hum tokens MINT kar rahe hain, 
    // Treasury se transfer nahi. Phir bhi ye yahan hai toh rehne do, nuksan nahi hai!
    #[account(mut)]
    pub treasury_token_account:Account<'info,TokenAccount>, 

    #[account(mut)]
    pub x_mint:Account<'info,Mint>, 

    // Buyer ka Token Wallet - Jahan naye tokens delivery honge.
    /* 
       FEEL POINT: YAHAAN 'INIT' KYUN NAHI HAI? 🤔
       Pichla Logic: Tumne sahi pakda! Naye tokens lene ke liye ATA hona chahiye. Lekin yahan 
       humne 'init' nahi kiya kyunki humne ye zimmedari FRONTEND (Test file) ko di hai.
       
       1. Frontend Check: Hamari test file transaction bhejane se pehle hi check 
          karti hai ki kya 'Batua' (ATA) bana hua hai? Agar nahi, toh wo wahan banati hai.
       
       2. Why? ➔ Taki program simple rahe aur extra compute units (gas) na lage. 
       
       3. Pro Tip: Agar tum chahte ho program khud banaye, toh hum Anchor ka 
          'init_if_needed' attribute use kar sakte hain. Lekin filhaal isey Frontend handle kar raha hai.

       ---
       ASLI FEEL: "DELIVERY vs BOX MAKING" 📦🏠
       Socho tumne Amazon (Vote App) se ek saman (X-Tokens) mangwaya:

       1. Program (Dukan/Delivery Boy): 🚚
          Delivery Boy bolta hai—"Main tokens lekar tumhare ghar (Wallet) aaunga, lekin 
          tumhare ghar ke bhar ek 'Saman rakhne ka dabba' (Token Account/ATA) pehle se 
          hona chahiye. Main dabba khud bana kar nahi dunga, main sirf saman usme daal dunga." 
       
       2. Frontend (User): 🔍
          Tum transaction bhejane se pehle sochte ho—"Arey, delivery boy aa raha hai, 
          kya mere ghar ke bahar dabba hai?"
          - Agar dabba pehle se hai, toh tum seedha Address bhej dete ho.
          - Agar dabba nahi hai, toh tum turant ek Mistry (Token Program) ko bulate ho, 
            dabba banwate ho, aur phir delivery boy ko bolte ho—"Ab saman daal do."

       3. Frontend mein ye kahan hota hai? (The Proof) 🔍
          Test file (tests/vote_app.ts) mein ye line dekho:
          ```typescript
          const buyerATA = await getOrCreateAssociatedTokenAccount(
             connection, buyer, xMint, buyer.publicKey
          );
          ```
          Ye line hi wo "Mistry" hai jo dabba check ya create karti hai.

       4. Phir Program (Rust) mein itna code kyon hai? 🤔
          - constraint=buyer_token_account.owner == buyer.key()
          - constraint=buyer_token_account.mint == x_mint.key()
          Ye lines program ka "Security Guard" 👮‍♂️ hain. Delivery boy dappe mein saman 
          dalne se pehle bas check karta hai: "Kya dabba usi bande ka hai?" aur 
          "Kya dabba usi token ke liye hai?". Simple!
    */
    #[account(
        mut,
        constraint=buyer_token_account.owner == buyer.key() @ VoteError::InvalidMint,
        constraint = buyer_token_account.mint == x_mint.key() @ VoteError::InvalidTokenAccountOwner,
    )]
    pub buyer_token_account:Account<'info,TokenAccount>, 

    // Wo authority jiske paas "Token Banao" ki permission hai.
    /// CHECK: Validated via seeds.
     #[account(seeds=[b"mint_authority"],bump)]
    pub mint_authority:AccountInfo<'info>, 

    #[account(mut)]
    pub buyer:Signer<'info>, // Banda jo paise de raha hai aur transaction sign kar raha hai.

    pub token_program:Program<'info,Token>,
    pub system_program:Program<'info,System>
}


// =============================================================================
// 3. REGISTER VOTER - Voter ki Digital Entry
// =============================================================================
#[derive(Accounts)]
pub struct RegisterVoter<'info> {
    #[account(mut)]
    pub authority:Signer<'info>, 

    // Har voter ka ek Unique Account banega.
    /*
       FEEL POINT: GLOBAL VOTER vs PER-PROPOSAL VOTE 🤔
       
       1. ABHI KA DESIGN (Global Voter ID):
       Seeds [b"voter", authority] ➔ Iska matlab hai: Ek User = Sirf Ek Voter Account.
       
       FEEL IT: 🗳️
       Ye bilkul waisa hai jaise tumhe ek "Voter ID Card" mila hai. Tum kisi bhi election 
       booth pe jaate ho, vote dete ho, aur officer tumhare card pe 'Ek Pakki Syahi' (Stamp) 
       laga deta hai: `proposal_voted = 1`. 
       
       Ab agar tum kisi dusre proposal pe vote dene jaoge, toh Security Guard (Constraint) 
       tumhara card check karega: `constraint = voter_account.proposal_voted == 0`. 
       Kyunki stamp lag chuka hai (Zero nahi hai), toh wo tumhe Dhaka dekar bahar nikaal dega! ❌
       
       RESULT: Abhi ke design mein ek banda poore system mein sirf ek baar vote kar sakta hai.

       ---

       2. AGAR MULTIPLE PROPOSALS PE VOTE DENA HO? (Per-Proposal PDA):
       Agar hum chahte hain ki user Proposal A pe bhi vote de aur Proposal B pe bhi, 
       toh humein PDA ke Seeds badalne padenge:
       ```rust
       // Agar hum aisa kar dein (Not current code, but possible):
       seeds = [b"voter", authority.key().as_ref(), &proposal_id.to_le_bytes()]
       ```
       FEEL IT: 🎫
       Ab har Proposal ke liye user ka ek Naya PDA (Naya Entry Ticket) banega.
       - Proposal #1 ke liye Ticket Address: [voter, Tum, 1] ➔ New PDA created.
       - Proposal #2 ke liye Ticket Address: [voter, Tum, 2] ➔ Another New PDA created.

       ISKA FAYDA/NUKSAN:
       - FAYDA: User har proposal mein vote kar payega (Unlimited Rides).
       - NUKSAN: User ko har vote ke liye thoda Rent (SOL) dena padega naye account ke liye.

       🌯 SUMMARY FOR WOW FEEL:
       - Global Design (Current): Ek hi account hai, state update hoti hai. User "Locked" hai. 🔒
         (Jaise: Ek Aadhaar card, ek hi baar use).
       - Per-Proposal Design: Har vote ek naya account (PDA) hai. (Jaise: Har ride ke liye alag ticket). 🎫
    */
    #[account(
        init,
        payer=authority,
        space = 8 + Voter::INIT_SPACE,
        seeds=[b"voter",authority.key.as_ref()],
        bump
    )]
    pub voter_account:Account<'info,Voter>, 

    pub system_program:Program<'info,System>
}

// =============================================================================
// 4. REGISTER PROPOSAL - Naya Proposal banana (Fee lagti hai)
// =============================================================================
#[derive(Accounts)]
pub struct RegisterProposal<'info> {
    #[account(mut)]
    pub authority:Signer<'info>, 

    // Proposal ka account - Isme "Proposal ID" ko use karke address banega.
    #[account(
        init,
        payer=authority,
        space = 8 + Proposal::INIT_SPACE,
        seeds=[b"proposal",proposal_counter_account.proposal_count.to_be_bytes().as_ref()],
        bump
    )]
    pub proposal_account:Account<'info,Proposal>, 
    
    #[account(mut)]
    pub proposal_counter_account:Account<'info,ProposalCounter>, 

    pub x_mint:Account<'info,Mint>,

    // Creator ka batua jahan se wo Token Fees pay karega.
    #[account(
        mut,
        constraint=proposal_token_account.mint == x_mint.key(),
        constraint = proposal_token_account.owner == authority.key()
    )]
    pub proposal_token_account:Account<'info,TokenAccount>, 
    
    // System ki tijori jahan tokens collect honge.
    #[account(mut,constraint=treasury_token_account.mint == x_mint.key())]
    pub treasury_token_account:Account<'info,TokenAccount>, 

    pub token_program:Program<'info,Token>,
    pub system_program:Program<'info,System>
}


// =============================================================================
// 5. VOTE - Vote cast karna (Fee lagti hai)
// =============================================================================
#[derive(Accounts)]
#[instruction(proposal_id:u8)] // Instruction ke input se proposal_id uthana
pub struct Vote<'info> {
    // Voter ka account check karo - Kya isne pehle vote toh nahi diya?
    #[account(
        mut,
        seeds =[b"voter",authority.key().as_ref()],bump,
        constraint = voter_account.proposal_voted == 0 @ VoteError::VoterAlreadyVoted 
     )]
    pub voter_account: Account<'info, Voter>, 

    pub x_mint: Account<'info, Mint>,

    // Voter tokens dega vote ke badle.
    #[account(
         mut,
         constraint = voter_token_account.mint == x_mint.key() @ VoteError::TokenMintMismatch,
         constraint = voter_token_account.owner == authority.key())]
    pub voter_token_account: Account<'info, TokenAccount>, 

    #[account(
        mut,
        constraint = treasury_token_account.mint == x_mint.key())]
       pub treasury_token_account: Account<'info, TokenAccount>, 
   
    // Jis proposal pe vote ho raha hai uska record update karne ke liye.
    #[account(mut, seeds =[b"proposal",proposal_id.to_be_bytes().as_ref()],bump)]
    pub proposal_account: Account<'info, Proposal>, 

    #[account(mut)]
    pub authority: Signer<'info>, 

    pub token_program: Program<'info, Token>,
}

// =============================================================================
// 6. PICK WINNER - Results declare karna
// =============================================================================
#[derive(Accounts)]
#[instruction(proposal_id: u8)]
pub struct PickWinner<'info> {
    // Winner record save karne wala account (The Global Scoreboard).
    /* 
       FEEL POINT: 'init_if_needed' kyon? (The Smart Switch 💡)
       Bhai, 'winner' account pure system mein sirf EK hi hai. 
       
       1. Agar sirf 'init' hota:
          Toh pehla winner declare hote hi account ban jata. Lekin doosre winner 
          ke waqt program crash ho jata kyunki "Account already exists!".
          
       2. Agar sirf 'Account' hota:
          Toh pehla winner kabhi declare hi nahi ho pata kyunki account shuru 
          mein exist hi nahi karta!
          
       SOLUTIONS (init_if_needed):
       Ye Solana ko bolta hai: "Bhai, agar board nahi hai toh naya BANAO (init), 
       aur agar pehle se bana hua hai toh bas use LOAD karo (Account) taaki 
       hum topper ka naam badal skein."
    */
    #[account(
        init_if_needed, 
        payer = authority,
        space = 8 + Winner::INIT_SPACE,
        seeds = [b"winner"],
        bump
    )]
    pub winner_account: Account<'info, Winner>, 

    // Proposal check karo ki kitne vote mile.
    // Note: Yahan 'to_le_bytes' use ho raha hai, seeds ka dhyaan rakhna!
    #[account(seeds = [b"proposal", proposal_id.to_le_bytes().as_ref()], bump)]
    pub proposal_account: Account<'info, Proposal>, 

    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

// =============================================================================
// 7. CLOSE PROPOSAL - Safai Abhiyaan (Account band karke SOL wapas lene ka process)
// =============================================================================
#[derive(Accounts)]
#[instruction(proposal_id: u8)]
pub struct CloseProposal<'info> {
    // FEEL POINT: 'close = destination' ka Magic ✨
    /* 
       Bhai, ye sabse 'Santushti' (Satisfaction) dene wala step hai. 
       Solana pe data rakhne ke liye humein thoda SOL (Rent) girvi rakhna padta hai.
       
       Jab hum 'close = destination' likhte hain, toh:
       1. Ye account blockchain ke shelf se turant MIIT jata hai (Delete). 🗑️
       2. Isne jo 'Rent Deposit' (SOL) pakad ke rakha tha, wo saara SOL nikal kar 
          seedha 'destination' ke pocket mein chala jata hai!
          
       FEEL IT: Ye bilkul waisa hai jaise Library Card wapas karne pe tumhe tumhare 
       'Security Deposit' ke paise cash wapas mil gaye. Paisa hi Paisa! 🤑
    */
    #[account(
        mut,
        seeds = [b"proposal", proposal_id.to_le_bytes().as_ref()],
        bump,
        close = destination, 
        constraint = proposal_account.authority == authority.key() @ VoteError::UnauthorizedAccess
    )]
    pub proposal_account: Account<'info, Proposal>,

    /// CHECK: Rent receive karne wala account.
    /* 
       FEEL POINT: Ye 'destination' kya hai? 🎯
       Bhai, ye wo 'Katora' (Wallet) hai jahan rent ka paisa girega. 
       
       Q: Ye kaunsa account hai? 
       A: Ye koi bhi ho sakta hai! Jab tum frontend se 'close_proposal' call 
          karoge, toh tum decide karoge ki paisa kahan jaye. 
          
       - Case 1: Agar tum 'destination' mein apna hi address bhejte ho, 
         toh rent tumhe wapas mil jayega.
       - Case 2: Agar tum chahte ho paisa kisi doosre 'Cold Wallet' mein jaye, 
         toh tum uska address yahan bhej sakte ho. 
         
       FRONTEND CONNECTION: 🖥️
       Bhai, ye address tumhari Frontend App (React/JS) decide karti hai. 
       Jab tum '.accounts({ destination: myWallet })' likhte ho, toh wo 
       address yahan 'destination' mein aa jata hai.
       
       Matalb: Program sirf rasta (Logic) dikhata hai, Manzil (Address) 
       humesha Frontend batata hai!
    */
    #[account(mut)]
    pub destination: AccountInfo<'info>, 

    #[account(mut)]
    pub authority: Signer<'info>,
}


// =============================================================================
// 8. CLOSE VOTER - Voter apna rent wapas le sakta hai
// =============================================================================
#[derive(Accounts)]
pub struct CloseVoter<'info> {
    /*
       Same story yahan bhi! Voter jab election khatam hone pe apna record delete 
       karta hai, toh use uska voter-card wala rent deposit (SOL) wapas mil jayega.
    */
    #[account(
        mut,
        seeds = [b"voter", authority.key.as_ref()],
        bump,
        close = authority // Rent vapas user (authority) ke wallet mein! 💸
    )]
    pub voter_account: Account<'info, Voter>,

    #[account(mut)]
    pub authority: Signer<'info>,
}

// =============================================================================
// 9. WITHDRAW SOL - Admin Vault se SOL nikalta hai
// =============================================================================
#[derive(Accounts)]
pub struct WithdrawSol<'info> {
    // Check karo ki kya banda sach mein Admin hai?
    #[account(
        seeds = [b"treasury_config"],
        bump,
        constraint = treasury_config.authority == authority.key() @ VoteError::UnauthorizedAccess
    )]
    pub treasury_config: Account<'info, TreasuryConfig>,

    // Vault jahan SOL rakha hai.
    /// CHECK: Validated via seeds and TreasuryConfig bump.
    #[account(
        mut,
        seeds = [b"sol_vault"],
        bump = treasury_config.bump
    )]
    pub sol_vault: AccountInfo<'info>,

    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}
