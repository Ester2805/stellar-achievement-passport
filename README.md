# Stellar Achievement Passport

Stellar Achievement Passport is a decentralized digital achievement passport built using Soroban smart contract on the Stellar testnet.

This project allows users to store their skills, workshop achievements, certificates, and learning milestones transparently on blockchain technology.

## Features

- Create digital achievements
- Store achievement ownership on blockchain
- View all achievements
- View achievements by owner wallet address
- Verify achievements
- Delete achievements
- Save achievement timestamp using blockchain ledger time

## Smart Contract Functions

### get_achievements()

Returns all stored achievements.

### create_achievement(owner, skill_name, category, level, description)

Creates a new digital achievement for a user.

### get_achievements_by_owner(owner)

Returns all achievements owned by a specific wallet address.

### verify_achievement(id)

Updates an achievement status to verified.

### delete_achievement(id)

Deletes an achievement based on achievement ID.

## Data Structure

```rust
pub struct Achievement {
    id: u64,
    owner: Address,
    skill_name: String,
    category: String,
    level: String,
    description: String,
    verified: bool,
    created_at: u64,
}

ID:CBNEDGMIJ3WOPAGSMGL4SRBY6XPI2WIYDGSI3BKP4PGG2KWEQHK5FFHI