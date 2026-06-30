# 🫙 Tip Jar

A Solana program built with the Anchor framework where any wallet can create their own personal tip jar and collect SOL. Each jar is a **Program Derived Address (PDA)** owned by its creator — anyone can tip into it, but only the owner can withdraw.

---

## How It Works

Every tip jar is a PDA seeded by the owner's public key:

```text
PDA = find_program_address(
    seeds: [b"tip_jar", owner_pubkey],
    program_id: tip_jar::ID
)
```

This makes each jar address **deterministic and unique per wallet** — no wallet can have two jars, and no two wallets share a jar address. The canonical bump seed is stored inside the account so the program can sign CPIs on the PDA's behalf without re-deriving it on every call.

---

## Project Structure

```tree
programs/tip_jar/
├── src/
│   ├── lib.rs              ← entry point: declare_id!, #[program] dispatcher
│   ├── constants.rs        ← TIP_JAR_SEED = b"tip_jar"
│   ├── error.rs            ← custom domain errors (ErrorCode)
│   ├── state.rs            ← TipJar account struct + SPACE constant
│   ├── instructions.rs     ← module router for all instructions
│   └── instructions/
│       ├── initialize.rs   ← creates the TipJar PDA
│       ├── tip.rs          ← transfers SOL into the jar
│       └── withdraw.rs     ← transfers SOL out of the jar (owner only)
└── tests/
    └── test_initialize.rs  ← LiteSVM integration test suite (8 tests)
```

---

## Instructions

| Instruction  | Who can call | What it does |
|--------------|--------------|--------------|
| `initialize` | Owner only   | Creates the caller's `TipJar` PDA. Stores `owner`, sets `total_tips = 0`, stores canonical `bump`. |
| `tip`        | Anyone       | Transfers `amount` lamports into a target jar via System Program CPI. Increments `total_tips` using `checked_add`. |
| `withdraw`   | Owner only   | Transfers `amount` lamports from the jar back to the owner. Guards against draining below rent-exempt floor. |

---

## Account Layout

```rust
pub struct TipJar {
    pub owner:      Pubkey,  // 32 bytes — the wallet that may withdraw
    pub total_tips: u64,     //  8 bytes — running historical total of all tips
    pub bump:       u8,      //  1 byte  — canonical PDA bump seed
}
// + 8 bytes Anchor discriminator = TipJar::SPACE = 49 bytes total
```

`total_tips` is a **historical counter** — it records all lamports ever tipped into the jar. It is never decremented by a withdrawal.

---

## Security Properties

### Authorization — two-layer defense on `withdraw`

```text
Signer<'info>       → proves the caller controls the wallet they claim to be
has_one = owner     → proves that wallet is the one recorded in the jar at init time
```

Both checks are independent and both are necessary. Neither alone is sufficient.

### Rent-exempt floor guard

Withdrawals are limited to lamports **above** the minimum rent-exempt balance:

```rust
let minimum_balance = Rent::get()?.minimum_balance(TipJar::SPACE);
let withdrawable    = jar_lamports.checked_sub(minimum_balance)?;
require!(amount <= withdrawable, ErrorCode::InsufficientFunds);
```

This prevents the owner from accidentally draining the account below rent-exemption, which would allow validators to garbage-collect and permanently delete the jar.

### Overflow protection

`total_tips` uses `checked_add` — returns `ErrorCode::ArithmeticOverflow` instead of silently wrapping on `u64` overflow.

### Zero-amount guard

Both `tip` and `withdraw` reject `amount = 0` via `require!(amount > 0, ErrorCode::ZeroAmount)` — preventing no-op transactions that waste compute.

### PDA seed validation

Every instruction that touches the `TipJar` account validates it via `seeds` + `bump` constraints. Passing a spoofed or wrong account fails immediately before the handler runs.

---

## Error Codes

| Code | Name                 | Trigger                                                      |
|------|----------------------|--------------------------------------------------------------|
| 6000 | `Unauthorized`       | Non-owner attempts to withdraw (`has_one` fires)             |
| 6001 | `ArithmeticOverflow` | `total_tips + amount` would exceed `u64::MAX`                |
| 6002 | `ZeroAmount`         | `amount = 0` passed to `tip` or `withdraw`                   |
| 6003 | `InsufficientFunds`  | Withdrawal would exceed the rent-exempt withdrawable surplus |

---

## Key Concepts Demonstrated

### PDA derivation and bump storage

```rust
#[account(
    init,
    seeds = [TIP_JAR_SEED, owner.key().as_ref()],
    bump,                          // Anchor finds canonical bump
    space = TipJar::SPACE,
    payer = owner,
)]
pub tip_jar: Account<'info, TipJar>,

// In handler:
jar.bump = ctx.bumps.tip_jar;     // stored for O(1) CPI signing
```

### CPI to System Program — `tip` (wallet signs)

```rust
let cpi_ctx = CpiContext::new(
    ctx.accounts.system_program.to_account_info(),
    system_program::Transfer {
        from: ctx.accounts.tipper.to_account_info(),
        to:   ctx.accounts.tip_jar.to_account_info(),
    },
);
system_program::transfer(cpi_ctx, amount)?;
```

### CPI to System Program — `withdraw` (PDA signs)

```rust
let signer_seeds: &[&[&[u8]]] = &[&[
    TIP_JAR_SEED,
    owner_key.as_ref(),
    &[ctx.accounts.tip_jar.bump],   // bump must be included
]];
let cpi_ctx = CpiContext::new_with_signer(
    ctx.accounts.system_program.to_account_info(),
    system_program::Transfer {
        from: ctx.accounts.tip_jar.to_account_info(),
        to:   ctx.accounts.owner.to_account_info(),
    },
    signer_seeds,                   // runtime verifies hash(seeds+program_id)==PDA
);
system_program::transfer(cpi_ctx, amount)?;
```

The difference between `CpiContext::new` and `CpiContext::new_with_signer` is the signing authority. In `tip`, a wallet keypair signs. In `withdraw`, the PDA has no keypair — the program proves authority by providing the seeds, and the runtime grants a virtual signature if the derivation matches.

---

## Setup & Running

### Prerequisites

- Rust + Solana toolchain
- Anchor CLI `1.0.1`
- `solana-keygen new` (if you don't have a local keypair)

### First-time setup

```bash
# Install JS dependencies
yarn install

# Build the program — generates target/deploy/tip_jar-keypair.json
anchor build

# Sync the generated program ID into declare_id!() and Anchor.toml
anchor keys sync

# Build again with the synced ID
anchor build
```

> **Why `anchor keys sync`?**
> The first `anchor build` generates a new keypair at `target/deploy/tip_jar-keypair.json`.
> `anchor keys sync` reads that keypair's public key and writes it into `declare_id!()` in `lib.rs`
> and into `Anchor.toml`. Without this step, your binary and your config disagree on the program address.

### Run tests

```bash
# Tests use LiteSVM — no local validator needed
cargo test

# With program log output
cargo test -- --nocapture

# Run a single test
cargo test test_initialize -- --nocapture
```

---

## Test Suite

Tests use **LiteSVM** — an in-process Solana VM. No validator required. Tests run in milliseconds.

```text
test test_initialize                          ... ok  (PDA created, owner/bump/total_tips correct)
test test_tip_increases_total_tips            ... ok  (CPI works, counter incremented)
test test_multiple_tips_accumulate_total_tips ... ok  (two tippers, total is sum)
test test_owner_can_withdraw_available_tips   ... ok  (PDA signing works, total_tips unchanged)
test test_cannot_withdraw_more_than_available ... ok  (rent floor guard fires)
test test_non_owner_cannot_withdraw           ... ok  (has_one rejects attacker)
test test_initialize_rejects_wrong_pda        ... ok  (seeds constraint enforced)
test test_zero_amount_tip_is_rejected         ... ok  (ZeroAmount guard fires)

test result: ok. 8 passed; 0 failed
```

---

## Data Flow

```text
initialize(owner)
  owner wallet ──────────────────────────────► rent deposit
                                               ┌─────────────┐
  Anchor derives PDA from                      │  TipJar PDA │
  [b"tip_jar", owner_pubkey] ─────────────────►│  owner      │
  stores bump in account                       │  total_tips │
                                               │  bump       │
tip(tipper, amount)                            └─────────────┘
  tipper wallet ──── System Program CPI ──────►│  lamports + │
  (tipper signs)                               │  total_tips │
                                               └─────────────┘
withdraw(owner, amount)
  tip_jar PDA ──── System Program CPI ─────────► owner wallet
  (program signs via signer_seeds)             │  lamports - │
  has_one=owner enforces authorization         │  total_tips unchanged
                                               └─────────────┘
```