// Import everything we need from the Anchor framework
use anchor_lang::prelude::*;

// Every Solana program needs a unique ID (public key).
// Anchor will replace this with the real one when we deploy.
declare_id("");

// Solana stores some hidden metadata in every account.
// Anchor uses an 8-byte "discriminator" at the start of each account
// to know what type of data it holds.
pub const ANCHOR_DISCRIMINATOR_SIZE: usize = 8;

// ============================
// PROGRAM LOGIC STARTS HERE
// ============================
#[program]
pub mod favourites {
    use super::*;
    
    // Main function: set a user's favourite number, color, hobbies.
    // This is what gets called when someone sends an instruction.
    pub fn set_favourite(
        context: Context<SetFavourites>, // Accounts required to run this function
        number: u64,                     // User's favourite number
        color: String,                   // Favourite color
        hobbies: Vec<String>             // Favourite hobbies
    ) -> Result<()> {
        // Print a log to Solana Explorer (good for debugging)
        msg!("Greetings from {}", context.program_id);

        // Grab the user's wallet address (public key)
        let user_pubkey = context.accounts.user.key();

        // Print all the favourites out
        msg!(
            "User: {user_pubkey} favourite number is {number}, \
             favourite color is {color}, \
             favourite hobbies are {hobbies:?}"
        );

        // Actually save the data into the on-chain account
        context.accounts.favorites.set_inner(Favourites {
            number,
            color,
            hobbies,
        });

        Ok(())
    }
}

// ============================
// DATA STRUCTURES
// ============================

// This struct represents the data stored in Solana accounts.
// Anchor marks it with #[account] so it knows how to handle it.
#[account]  
#[derive(init_space)]  // Anchor auto-calculates how much space this needs
pub struct Favourites {
    pub number: u64,  // Store a number (e.g. 42)
    
    // A short piece of text, max 50 characters (e.g. "blue")
    #[max_len(50)]
    pub color: String,

    // A list of hobbies (e.g. ["coding", "reading"])
    // Each hobby can be up to 50 chars, and total list up to 5 items
    #[max_len(5,50)]
    pub hobbies: Vec<String>,
}

// ============================
// ACCOUNTS CONTEXT
// ============================

// This struct lists all accounts required by `set_favourite`.
// Think of it like a "checklist" Solana runs before executing.
#[derive(Accounts)]
pub struct SetFavourites<'info> {
    // The user sending the transaction.
    // `mut` means their account can be changed (like paying fees).
    #[account(mut)]
    pub user: Signer<'info>,
    
    // The account where we store the Favourites data.
    #[account(
        init_if_needed,  // Create if it doesn’t exist, otherwise reuse
        payer = user,    // The user pays for account creation
        space = ANCHOR_DISCRIMINATOR_SIZE + Favourites::init_space,  
        // Total space = 8 bytes discriminator + data size
        seeds = [b"favorites", user.key().as_ref()],  // Derive a unique address
        bump,  // Extra "nonce" to make sure the address is valid
    )]
    pub favorites: Account<'info, Favourites>,
    
    // Always required for account creation in Solana.
    pub system_program: Program<'info, System>,
}
