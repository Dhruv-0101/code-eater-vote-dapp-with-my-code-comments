/**
 * =============================================================================
 * 🗳️ VOTE APP: THE 10-USER FLOW (Asli Feel Story) 🚀
 * =============================================================================
 *
 * Bhai, ye file tumhe poore program ka 'Zinda Example' dikhayegi.
 * Socho hamare paas 10 log hain jo is Vote App ko use kar rahe hain.
 *
 * 👥 KIRDAR (The Characters):
 * 1. Admin (1 person): Akash (The Owner)
 * 2. Creators (2 people): Priya & Rohan (Jo elections karwana chahte hain)
 * 3. Voters (7 people): User 1 se User 7 tak.
 *
 * CHALO KAHANI SHURU KARTE HAIN! 🎬
 */

// -----------------------------------------------------------------------------
// PHASE 1: Dukan ki Opening (Initialize Treasury) 🏪
// -----------------------------------------------------------------------------
/*
   Akash (Admin) system ko setup karta hai. 
   Settings: 1 Token = 0.1 SOL, Tokens per purchase = 10 X-Tokens.
   Akash ne 'TreasuryConfig' account banaya aur system ko 'Life' di.
*/

// -----------------------------------------------------------------------------
// PHASE 2: Tickets ki Sale (Buy Tokens) 💸
// -----------------------------------------------------------------------------
/*
   Ab saare 9 log (Priya, Rohan, aur 7 Voters) Akash ki dukan pe aate hain.
   - Sab 0.1 SOL pay karte hain.
   - Akash ka program (Delivery Boy) unke wallet mein 10 X-Tokens (Tickets) daal deta hai.
   
   HISHAB-KITAB (Bank check):
   - Akash ka 'sol_vault' (Vault): 0.9 SOL jama ho gaye! 💰
   - Har ek user ke paas: 10 X-Tokens hain.
*/

// -----------------------------------------------------------------------------
// PHASE 3: Election Launch (Register Proposals) 📢
// -----------------------------------------------------------------------------
/*
   Priya aur Rohan apne-apne mudde (Proposals) lekar aate hain. 
   
   1. Priya ka Proposal (#1): "College Trip to Goa 🌴"
      - Priya 2 X-Tokens fee deti hai (Admin ka double fayda!).
   2. Rohan ka Proposal (#2): "New Gaming PC in Library 🎮"
      - Rohan bhi 2 X-Tokens fee deta hai.
      
   HISHAB-KITAB:
   - Akash ki 'treasury_token_account' (Tijori): 4 X-Tokens jama (Fees).
   - Priya & Rohan: Ab sirf 8 X-Tokens bache hain unke paas.
*/

// -----------------------------------------------------------------------------
// PHASE 4: The Big Vote (Cast Votes) 🗳️✨
// -----------------------------------------------------------------------------
/*
   Ab 7 voters (User 1-7) vote dene aate hain. 
   Har vote ki fee: 1 X-Token.
   
   - User 1, 2, 3: Vote dete hain Priya ko (Total Votes for Priya = 3).
   - User 4, 5: Vote dete hain Rohan ko (Total Votes for Rohan = 2).
   - User 6, 7: Abhi soke nahi uthe (No votes yet).
   
   HISHAB-KITAB:
   - Akash ki Tijori: Pehle 4 the + ab 5 aur aa gaye = 9 X-Tokens! 🤑
   - Voters: Jin-jin ne vote diya, unke paas ab 9 X-Tokens bache hain.
*/

// -----------------------------------------------------------------------------
// PHASE 5: The Winner Announcement (Pick Winner) 🏅
// -----------------------------------------------------------------------------
/*
   Election ki deadline khatam! Akash 'pick_winner' function call karta hai.
   
   Step 1: Admin check karta hai Priya (ID #1) ka score. Score = 3.
           - Board (winner_account) empty tha, toh board pe Priya ka naam likha gaya.
           - Board: "Leader = Priya, Votes = 3".
           
   Step 2: Admin check karta hai Rohan (ID #2) ka score. Score = 2.
           - Kya 2 > 3? (False). ❌
           - Board nahi badla. Priya abhi bhi champion hai!
           
   Step 3: EVENT FIRE! 📢 "PRIYA IS THE WINNER!" 🥳
*/

// -----------------------------------------------------------------------------
// PHASE 6: Paisa Vasooli & Safai (Withdraw & Close) 🧹💰
// -----------------------------------------------------------------------------
/*
   Akash (Admin) ke maze:
   1. Akash 'withdraw_sol' call karta hai aur Vault se 0.9 SOL apne personal 
      wallet mein nikal leta hai. Asli profit!
   2. Akash chahe toh Tijori ke 9 X-Tokens ko wapas bech sakta hai. 
   
   Cleaning:
   - Users 'close_voter' call karte hain apna rent (SOL) wapas lene ke liye.
   - Priya/Rohan proposals ko close karte hain rent wapas lene ke liye.
*/

/**
 * =============================================================================
 * 🌯 WOW SUMMARY:
 * =============================================================================
 * 1. User ne SOL diya ➔ Use Tokens mile.
 * 2. User ne Tokens fee di ➔ Proposal/Vote hua.
 * 3. Tokens wapas Admin ke paas gaye (Recycling). ♻️
 * 4. Admin ke paas SOL bhi aaya aur Tokens bhi wapas mile. Masterstroke! 🧠
 *
 * FEEL AAYA? 🚀🔥
 * Ye poora 10-user flow tumhe ye dikhata hai ki kaise her account, her instruction
 * aur her token ek dusre se link hai!
 * =============================================================================
 */
