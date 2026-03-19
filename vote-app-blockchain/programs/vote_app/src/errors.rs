use anchor_lang::prelude::*;

// =============================================================================
// VOTE ERRORS - Jab kuch galat hota hai toh ye codes aate hain
// =============================================================================
#[error_code]
pub enum VoteError {
    #[msg("Deadline must be a future timestamp")]
    InvalidDeadline, // Deadline past mein nahi ho sakti.
    
    #[msg("Proposal counter has already been initialized")]
    ProposalCounterAlreadyInitialized, // Dukan ek hi baar khulti hai bhai!

    #[msg("Maximum proposal limit reached")]
    ProposalCounterOverflow, // Jab bohot zyada proposals ho jayein.

    #[msg("Voting period has ended for this proposal")]
    ProposalEnded, // Time khatam, ab vote nahi dal sakte.

    #[msg("Vote count overflow - maximum votes exceeded")]
    ProposalVotesOverflow, // Votes ki limit paar ho gayi.

    #[msg("Cannot declare winner while voting is still active")]
    VotingStillActive, // Pehle voting toh khatam hone do!

    #[msg("No votes have been cast for this proposal")]
    NoVotesCast, // Kisi ne vote hi nahi diya toh winner kaisa?

    #[msg("You are not authorized to perform this action")]
    UnauthorizedAccess, // Ye tumhare bas ki baat nahi, Admin se pucho.
    
    #[msg("Token mint does not match the expected mint")]
    TokenMintMismatch, // Galat token leke aa gaye ho.

    #[msg("Voter has already voted on this proposal")]
    VoterAlreadyVoted, // Ek baar vote kaafi hai, dobara nahi!

    #[msg("Token account is not owned by the expected wallet")]
    InvalidTokenAccountOwner, // Ye wallet tumhara nahi lagta.

    #[msg("Provided mint account is invalid")]
    InvalidMint, // Token Mint hi galat hai.
}