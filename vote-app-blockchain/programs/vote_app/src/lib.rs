use anchor_lang::prelude::*;
mod contexts;
mod state;
use contexts::*;
mod errors;
use errors::*;
mod events;
use events::*;

declare_id!("Bc58xf4pTsFyTrMVfQXQCdDBu7uG4zqPgKeUMnLsVaZz");
use anchor_lang::system_program;
use anchor_spl::token::{mint_to, transfer, MintTo, Transfer};

/*
================================================================================
VOTE APP - MAIN LOGIC (THE BRAIN)
================================================================================
Bhai, ye file tumhare program ka 'Dimaag' hai. Contexts aur State Sirf structure hain,
lekin asli 'Kaam' (logic) yahi hota hai.
Feel lo har function ki:
*/

#[program]
pub mod vote_app {
    use super::*;

    // -------------------------------------------------------------------------
    // 1. INITIALIZE TREASURY: Dukan ki pehli opening
    // -------------------------------------------------------------------------
    // Iska kaam hai poore system ko life dena.
    // Hum SOL price set karenge, token amount set karenge, aur counter zero karenge.
    pub fn initialize_treasury(
        ctx: Context<InitializeTreasury>,
        sol_price: u64, // 1 Token kharidne ke liye kitne SOL lamports chahiye
        tokens_per_purchase: u64, // 1 baar mein user ko kitne tokens milenge
    ) -> Result<()> {
        // Hamare 'treasury_config' account (PDA) mein settings bhar rahe hain
        let treasury_config_account = &mut ctx.accounts.treasury_config_account;
        treasury_config_account.authority = ctx.accounts.authority.key();
        treasury_config_account.bump = ctx.bumps.sol_vault; // PDA ka bump save karlo baad mein kaam ayega
        treasury_config_account.sol_price = sol_price;
        treasury_config_account.x_mint = ctx.accounts.x_mint.key();
        treasury_config_account.tokens_per_purchase = tokens_per_purchase;

        // Event fire karo - Taaki frontend ya bots ko pata chale ki system ready hai!
        emit!(TreasuryInitialized {
            authority: ctx.accounts.authority.key(),
            x_mint: ctx.accounts.x_mint.key(),
            sol_price,
            tokens_per_purchase,
            timestamp: Clock::get()?.unix_timestamp,
        });

        // Proposal Counter initialize karo. Default hum 1 se start karte hain.
        let proposal_counter_account = &mut ctx.accounts.proposal_counter_account;

        // Security check: Kahin ye pehle se toh initialized nahi hai?
        require!(
            proposal_counter_account.proposal_count <= 1, // Agar pehle se initialized hai toh count 1 ya zyada hoga
            VoteError::ProposalCounterAlreadyInitialized
        );

        proposal_counter_account.proposal_count = 1;
        proposal_counter_account.authority = ctx.accounts.authority.key();

        emit!(ProposalCounterInitialized {
            authority: ctx.accounts.authority.key(),
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    // -------------------------------------------------------------------------
    // 2. BUY TOKENS: SOL do, X-Tokens lo
    // -------------------------------------------------------------------------
    // Is function ka kaam hai User se SOL lena aur usey X-Tokens 'Paida' (Mint) karke dena.
    /*
       =========================================================================
       🚀 MASTER COMPARISON: TEENO CPI KA FARAK (Feel lo!)
       =========================================================================

       Bhai, ye table dimaag mein chhap lo, Solana development aasaan ho jayegi:

       | Feature        | SOL Transfer 🏦      | Token Transfer 💸    | Token Minting 🖨️     |
       |----------------|----------------------|----------------------|----------------------|
       | Kaunsa Manager?| System Program       | Token Program        | Token Program        |
       | Kya kaam hai?  | system_program::Xfer | token::transfer      | token::mint_to       |
       | Asli Maal?     | SOL (Lamports)       | SPL Tokens (X-Token) | Naye Tokens (X-Token)|
       | Signer Kaun?   | User (Human 🤝)      | User (Human 🤝)      | PDA (Robot 🤖)       |
       | Context?       | CpiContext::new      | CpiContext::new      | CpiContext::new_w_signer |
       | Feel?          | Bank se Cash bhejna  | Purane tickets dena  | Naye tickets PRINT   |

       NOTE:
       - Transfer mein humesha 'Purana Maal' move hota hai (Kahin se nikal ke kahin jana).
       - Minting mein naya maal 'Paida' hota hai (Supply badhti hai).
       =========================================================================
    */
    /*
       BADA COMPARISON: SOL vs MINT vs TRANSFER 📝

       Bhai, yahan confuse mat hona! Teeno CPI alag cheezein hai:

       1. SOL Transfer (in buy_tokens):
          - Program: System Program.
          - Context: `CpiContext::new` (User ki signature chal gayi).
          - Feel: "Bank se paise (SOL) nikalna".

       2. Token MINTING (in buy_tokens):
          - Program: Token Program.
          - Context: `CpiContext::new_with_signer` (PDA sign kar raha hai).
          - Feel: "Naye paise (Tokens) print karna".

       3. Token TRANSFER (Exactly YAHAN):
          - Program: Token Program.
          - Context: `CpiContext::new` (Kyunki User ne authority di hai).
          - Feel: "Purane tickets (Tokens) ek wallet se dusre mein bhejna".

       Yahan `new_with_signer` kyon nahi?
       Kyunki yahan authority PDA nahi, balki 'Creator' (User) khud hai.
       Usne transaction sign kiya hai, toh PDA ka panga nahi hai!
    */
    /*
    ================================================================================
    🚀 SOLANA SYNTAX CHEAT CODE (Feel the Magic ✨)
    ================================================================================
    Bhai, agar tumhe ye 3 steps samajh aa gaye, toh tum Solana ke KING ho! 👑

    Har CPI (Cross Program Call) ek 'Chitthi' bhejne jaisa hai:

    1. FORM BHARO (The Struct): 📝
       - SOL ke liye: `system_program::Transfer { from, to }`
       - Token Transfer: `token::Transfer { from, to, authority }`
       - Token Minting: `token::MintTo { mint, to, authority }`

    2. ENVELOPE CHUNO (The Context): ✉️
       - Agar tumne khud sign kiya hai (Human 🤝): `CpiContext::new(Program, Form)`
       - Agar Robot (PDA 🤖) sign kar raha hai: `CpiContext::new_with_signer(Program, Form, Seeds)`

    3. BUTTON DABAAO (The Action): 🔘
       - SOL: `system_program::transfer(context, amount)?`
       - Token Transfer: `token::transfer(context, amount)?`
       - Token Minting: `token::mint_to(context, amount)?`

    WOW POINT: 🌟
    Notice kiya? Tokens ke liye hum 'token::' program use karte hain, aur SOL ke liye
    'system_program::'. Syntax bilkul same hai, bas 'Form' aur 'Manager' badal jaate hain!
    ================================================================================
    */
    pub fn buy_tokens(ctx: Context<BuyTokens>) -> Result<()> {
        // Pehle system settings (TreasuryConfig) se rate nikaalo
        let treasury_config_account = &ctx.accounts.treasury_config_account;
        let sol_to_pay = treasury_config_account.sol_price;
        let token_amount = treasury_config_account.tokens_per_purchase;

        // -------------------------------------------------------------------------
        // STEP A: Paisa Vasooli (SOL Transfer) - User -> Program Vault
        // -------------------------------------------------------------------------
        /*
           FEEL POINT: CPI (Cross-Program Invocation) 📞
           Q: Hamara program (Vote App) khud kisi ke wallet se SOL kyon nahi nikal sakta?
           A: Kyunki ye power sirf Solana ke 'System Program' (Bank Manager) ke paas hai.
           Hamari dukan (Vote App) manager ko bas Order de sakti hai.

           ---
           BADE KAHANI KA TWIST: CpiContext::new vs new_with_signer 🤔

           1. STEP A (CpiContext::new): 🤝
              Hum 'new' use karte hain kyunki yahan Buyer (Human) ne transaction pehle hi
              sign kar di hai. Ye bilkul waisa hai jaise customer bank counter pe khud
              'Check' sign karke de raha hai. Manager ko sirf sign dekhna hai.

           2. STEP B (CpiContext::new_with_signer): 🤖✨
              Yahan authority ek PDA (Robot) hai. Robot ke paas pen nahi hai check sign
              karne ko. Isliye hum manager ko Robot ke 'Seeds' (DNA/Aadhaar) dikhate hain.
              Ye Seeds hi Robot ki 'Virtual Signature' ban jate hain.
              Isliye 'new_with_signer' use hota hai (Signer Seeds ke saath).
           ---

           Isko 3 steps mein samjho:
           1. FORM BHARO (Instruction Data):
              `Transfer { from, to }` ➔ Isme humne likha ki SOL 'Buyer' se 'Vault' ko jayega.

           2. ENVELOPE MEIN DALO (CpiContext):
              `CpiContext::new` ➔ Isme hum 'Bank Manager' ko batate hain ki hamara kaam (The Form) kar do.

           3. REQUEST SUBMIT KARO (Action!):
              `system_program::transfer` ➔ Ye line call hote hi Bank Manager (System Program) active hota
              hai, transfer karta hai, aur control humein wapas deta hai.
        */
        let transfer_ix = system_program::Transfer {
            from: ctx.accounts.buyer.to_account_info(),
            to: ctx.accounts.sol_vault.to_account_info(),
        };

        let cpi_ctx_sol =
            CpiContext::new(ctx.accounts.system_program.to_account_info(), transfer_ix);

        system_program::transfer(cpi_ctx_sol, sol_to_pay)?;

        // -------------------------------------------------------------------------
        // STEP B: Tokens ki Factory (Minting) - Printing New Tokens
        // -------------------------------------------------------------------------
        /*
           REAL LIFE STORY: "Robot Manager aur Sarkaari Printing Press" 🤖🖨️

           KAHANI KA TWIST:
           Hum naye tokens (Paise) print karwana chahte hain. Lekin tokens print karne
           ki permission sirf 'Mint Authority' ke paas hai.
           Hamari Authority koi insaan nahi, ek ROBOT (PDA) hai jiska naam hai 'mint_authority'.
           Robot ke paas haath (Private Key) nahi hote sign karne ko, toh kya karega?

           CHALO STEP-BY-STEP DEKHTE HAIN:
        */

        // 1. SEEDS (Robot ka DNA/Aadhaar Card) �
        // Robot Printing Press ke counter pe jaata hai aur apna DNA (Seeds) dikhata hai.
        // Wo bolta hai: "Bhai, main wahi Robot hoon jo 'mint_authority' word aur
        // is khass 'Bump' (The Dhaka) se bana hai."
        // - .as_ref() ➔ Bas string ko Solana ki bhasha (Bytes) mein badalna hai.
        /*
           FEEL POINT: Ye 'ctx.bumps.mint_authority' kya hai? 🤔
           Bhai, Anchor bada smart hai. Jab tumne 'mint_authority' PDA banaya tha,
           Anchor ne hi check kiya tha ki address ko 'Curve' se hatane ke liye kitne
           zor ka dhakka (Bump) dena padega.

           Usne wo 'Bump number' (e.g. 254) apni ek diary mein save kar liya jiska
           naam hai 'ctx.bumps'.

           AAKIRI FEEL (Kyon chahiye?):
           PDA sign karne ke liye humein seeds + vahi specific bump dena padta hai.
           Ye bilkul waisa hai ki mere paas 'Aadhaar Card' (Seeds) toh hai, lekin mera
           asli proof meri ungli ki 'Angutha chap' (Bump) hai. Uske bina signature
           paka (verify) nahi hoga!
        */
        let mint_authority_seeds = &[
            b"mint_authority".as_ref(),  // Seed 1 (Naam)
            &[ctx.bumps.mint_authority], // Seed 2 (Bump - DNA ka special code)
        ];

        // 2. SIGNER_SEEDS (Envelope ka Panga) 📂📂
        // Printing Press ka manager thoda sanaki hai. Wo bolta hai: "Aadhaar Card seedha
        // mat do, pehle use ek Envelope (Slice) mein dalo, phir use ek Master Box
        // (Outer Slice) mein dalo, tabhi main file aage badhaunga."
        // - [..] ➔ "Poora card (seeds) nikaalo."
        // - Inner & ➔ "Lifafe mein dalo."
        // - Outer &[] ➔ "Bade bore mein dalo." (Slices ki Slice)
        let signer_seeds = &[&mint_authority_seeds[..]];

        // 3. BOOKING FORM (Accounts Involved) 📝
        // Ab hum ek 'Booking Form' (MintTo) bharte hain jispe likha hai:
        // - Kaunsa token print karna hai? (x_mint)
        // - Kise deliver karna hai? (buyer_token_account)
        // - Malik kaun hai jo order de raha hai? (mint_authority PDA)
        let cpi_accounts = MintTo {
            mint: ctx.accounts.x_mint.to_account_info(),
            to: ctx.accounts.buyer_token_account.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };

        // 4. VERIFICATION WINDOW (CpiContext with Signer) ✅
        // Hum manager ko 'Bore' (Signer Seeds) aur 'Form' (CpiAccounts) de dete hain.
        // Manager hamara DNA (Seeds) check karta hai, agar match ho gaya toh wo
        // hamara 'Digital Signature' (Virtual signing) transaction pe laga deta hai.
        let cpi_ctx_mint = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer_seeds, // PDA ki 'Virtual Signature' ya 'Face ID' yahan ja rahi hai
        );

        // 5. PRINT ACTION! (mint_to call) 🖨️✨
        // Sab kuch sahi raha toh 'Token Program' ka Printing Press chalta hai
        // aur turant naye tokens (token_amount) paida ho jate hain!
        mint_to(cpi_ctx_mint, token_amount)?;

        // -------------------------------------------------------------------------
        // STEP C: Khabar Phelao (Emit Event) 📢
        // -------------------------------------------------------------------------
        emit!(TokensPurchased {
            buyer: ctx.accounts.buyer.key(),
            sol_paid: sol_to_pay,
            tokens_received: token_amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(()) // Sab kuch thik thak ho gaya!
    }

    // -------------------------------------------------------------------------
    // 3. REGISTER VOTER: Identity register karna
    // -------------------------------------------------------------------------
    pub fn register_voter(ctx: Context<RegisterVoter>) -> Result<()> {
        // Bas data save karo: "Ye banda voter hai"
        let voter_account = &mut ctx.accounts.voter_account;
        voter_account.voter_id = ctx.accounts.authority.key();
        // Default: isne koi vote nahi diya (state.rs mein humne 0 default rakha tha)

        emit!(VoterRegistered {
            voter: ctx.accounts.authority.key(),
            voter_account: ctx.accounts.voter_account.key(),
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    // -------------------------------------------------------------------------
    // 4. REGISTER PROPOSAL: Election/Proposal khada karna
    // -------------------------------------------------------------------------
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
    pub fn register_proposal(
        ctx: Context<RegisterProposal>,
        proposal_info: String,
        deadline: i64,
        token_fee: u64,
    ) -> Result<()> {
        let clock = Clock::get()?;
        // Deadline future mein honi chahiye, kal ka election aaj nahi ho sakta!
        require!(deadline > clock.unix_timestamp, VoteError::InvalidDeadline);

        // ---------------------------------------------------------------------
        // STEP A: Tokens ki transfer (Creator -> Treasury)
        // ---------------------------------------------------------------------

        let cpi_accounts = Transfer {
            from: ctx.accounts.proposal_token_account.to_account_info(), // Kahan se nikle?
            to: ctx.accounts.treasury_token_account.to_account_info(), // Kahan jaye? (Treasury Tijori)
            authority: ctx.accounts.authority.to_account_info(),       // Signer kaun hai?
        };

        // Yahan CpiContext::new isliye kyunki Creator ne sign kar diya hai
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);

        // Actual transfer command (Token Program Manager action mein!)
        transfer(cpi_ctx, token_fee)?;

        // ---------------------------------------------------------------------
        // STEP B: Proposal ki details account mein save karo
        // ---------------------------------------------------------------------
        /*
           ABHI KA KAAM: Ab hum 'Blockchain Register' mein likh rahe hain ki
           ek naya Chunav (Proposal) khada ho gaya hai.
        */
        let proposal_account = &mut ctx.accounts.proposal_account;
        proposal_account.proposal_info = proposal_info;
        proposal_account.deadline = deadline;
        proposal_account.authority = ctx.accounts.authority.key();
        proposal_account.number_of_votes = 0; // Fresh proposal, Zero votes!

        // ---------------------------------------------------------------------
        // STEP C: Counter update karo (Unique Identity ke liye)
        // ---------------------------------------------------------------------
        let proposal_counter_account = &mut ctx.accounts.proposal_counter_account;
        proposal_account.proposal_id = proposal_counter_account.proposal_count;

        // Counter ko 1 badhao, taki agle ko agla number mile
        proposal_counter_account.proposal_count = proposal_counter_account
            .proposal_count
            .checked_add(1)
            .ok_or(VoteError::ProposalCounterOverflow)?;

        emit!(ProposalCreated {
            proposal_id: proposal_account.proposal_id,
            creator: proposal_account.authority,
            proposal_info: proposal_account.proposal_info.clone(),
            deadline: proposal_account.deadline,
            timestamp: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    // -------------------------------------------------------------------------
    // 5. CAST VOTE: Vote dalna
    // -------------------------------------------------------------------------
    pub fn proposal_to_vote(ctx: Context<Vote>, proposal_id: u8, token_fee: u64) -> Result<()> {
        let clock = Clock::get()?;
        let proposal_account = &mut ctx.accounts.proposal_account;

        // Check 1: Kya election khatam toh nahi ho gaya?
        require!(
            proposal_account.deadline > clock.unix_timestamp,
            VoteError::ProposalEnded
        );

        // Contexts.rs mein humne 'constraint' laga ke rakha hai ki banda 1 baar hi vote kare.
        // Toh yahan humein dobara check karne ki zaroorat nahi.

        // STEP A: Voter se fee lo. Voter -> Treasury
        let cpi_accounts = Transfer {
            from: ctx.accounts.voter_token_account.to_account_info(),
            to: ctx.accounts.treasury_token_account.to_account_info(),
            authority: ctx.accounts.authority.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        transfer(cpi_ctx, token_fee)?;

        // STEP B: Update Voter Profile
        let voter_account = &mut ctx.accounts.voter_account;
        voter_account.proposal_voted = proposal_id; // Record ki isne yahan vote diya hai

        // STEP C: Proposal ka vote counter badhao
        proposal_account.number_of_votes = proposal_account
            .number_of_votes
            .checked_add(1)
            .ok_or(VoteError::ProposalVotesOverflow)?;

        emit!(VoteCast {
            voter: ctx.accounts.authority.key(),
            proposal_id,
            total_votes: proposal_account.number_of_votes,
            timestamp: clock.unix_timestamp,
        });

        Ok(())
    }

    // -------------------------------------------------------------------------
    // 6. PICK WINNER: Chunav ka nateja (Leaderboard Update)
    // -------------------------------------------------------------------------
    pub fn pick_winner(ctx: Context<PickWinner>, proposal_id: u8) -> Result<()> {
        let clock = Clock::get()?;
        let proposal = &ctx.accounts.proposal_account;
        let winner = &mut ctx.accounts.winner_account;

        // Check: Deadline khatam honi chahiye pehle!
        require!(
            clock.unix_timestamp >= proposal.deadline,
            VoteError::VotingStillActive
        );

        // Vote toh hone chahiye
        require!(proposal.number_of_votes > 0, VoteError::NoVotesCast);

        // ---------------------------------------------------------------------
        // FEEL POINT: TOPPER DASHBOARD LOGIC (High Score 🎮)
        // ---------------------------------------------------------------------
        /*
           Bhai, ye winner_account ek permanent 'Scoreboard' hai.
           Ye hamesha abhi tak ka 'Global Topper' save karta hai.

           EXAMPLE:
           1. Scoreboard pe pehle se likha hai: "ID #2, 50 Votes".
           2. Ab Proposal #5 aata hai 70 votes lekar.
           3. 'if 70 > 50' ➔ Condition True! 🏆
           4. Board mitao aur naya Topper likho: "ID #5, 70 Votes".

           Agar Proposal #6 aata hai sirf 40 votes lekar, toh condition
           fail ho jayegi (40 > 70 is false) aur board nahi badlega!
        */
        if proposal.number_of_votes > winner.winning_votes {
            // Board update karo: Ab naya champion 'proposal_id' hai
            winner.winning_proposal_id = proposal_id;
            winner.winning_votes = proposal.number_of_votes;
            winner.proposal_info = proposal.proposal_info.clone();
            winner.declared_at = clock.unix_timestamp;

            // Pura mela (Event) mein khabar phelao! 📢
            emit!(WinnerDeclared {
                winning_proposal_id: proposal_id,
                proposal_info: proposal.proposal_info.clone(),
                total_votes: proposal.number_of_votes,
                declared_by: ctx.accounts.authority.key(),
                timestamp: clock.unix_timestamp,
            });
        }

        Ok(())
    }

    // -------------------------------------------------------------------------
    // 7. CLEANUP: Proposal account close karo (Solana cleanup)
    // -------------------------------------------------------------------------
    pub fn close_proposal(ctx: Context<CloseProposal>, proposal_id: u8) -> Result<()> {
        let clock = Clock::get()?;
        // Deadline check, election ke beech mein account close nahi kar sakte!
        require!(
            clock.unix_timestamp >= ctx.accounts.proposal_account.deadline,
            VoteError::VotingStillActive
        );

        emit!(ProposalClosed {
            proposal_id,
            rent_recovered: ctx.accounts.proposal_account.to_account_info().lamports(),
            recovered_to: ctx.accounts.authority.key(),
            timestamp: clock.unix_timestamp,
        });
        // Contexts.rs mein 'close' constraint laga hai, toh logic apne aap execute ho jayega.
        Ok(())
    }

    // -------------------------------------------------------------------------
    // 8. CLEANUP: Voter profile hatana
    // -------------------------------------------------------------------------
    pub fn close_voter(ctx: Context<CloseVoter>) -> Result<()> {
        emit!(VoterAccountClosed {
            voter: ctx.accounts.voter_account.voter_id,
            rent_recovered_to: ctx.accounts.authority.key(),
            timestamp: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    // -------------------------------------------------------------------------
    // 9. ADMIN WITHDRAW: Tijori se SOL nikalna
    // -------------------------------------------------------------------------
    // Jab vault mein bohot SOL jama ho jaye, Admin use nikaal sakta hai.
    pub fn withdraw_sol(ctx: Context<WithdrawSol>, amount: u64) -> Result<()> {
        let treasury_config = &ctx.accounts.treasury_config;

        // Vault (PDA) se SOL nikalne ke liye humein 'signer_seeds' chahiye.
        // NOTE: Yahan hum 'treasury_config.bump' use kar rahe hain jo humne
        // Initialization ke time save kiya tha. Ye wahi 'Dhaka' (Bump) hai jo PDA
        // banane ke liye maara tha!
        let sol_vault_seeds = &[b"sol_vault".as_ref(), &[treasury_config.bump]];
        let signer_seeds = &[&sol_vault_seeds[..]];

        let transfer_ix = system_program::Transfer {
            from: ctx.accounts.sol_vault.to_account_info(),
            to: ctx.accounts.authority.to_account_info(),
        };

        // PDA sign kar raha hai withdrawal transaction ko
        system_program::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                transfer_ix,
                signer_seeds,
            ),
            amount,
        )?;

        emit!(SolWithdrawn {
            authority: ctx.accounts.authority.key(),
            amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }
}
