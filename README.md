# scholarfi-contracts

Anchor workspace for ScholarFi on-chain programs.

## Program: `scholarfi_school_leaderboard`

Devnet POC that maintains school score PDAs only (no SAS / vault yet).

| Account | Seeds |
|---------|-------|
| `GlobalConfig` | `[b"config"]` |
| `SchoolBoard` | `[b"school", institution_id.to_le_bytes()]` |
| `StudentScore` | `[b"student", school_board, student]` |
| `ProcessedAchievement` | `[b"processed", submission_hash]` |

**Instructions:** `initialize`, `init_school`, `record_score`, `set_paused`

**Program id (devnet / localnet):** `9H5oUgPiu6AZKP6BTwSZ2z7gQSCg3d1Gxmk6q3ZSK9yF`

**Devnet deploy:** [Explorer](https://explorer.solana.com/address/9H5oUgPiu6AZKP6BTwSZ2z7gQSCg3d1Gxmk6q3ZSK9yF?cluster=devnet)  
Deploy tx: `55jii6Dt7LMwgjpJVDnZkNuYajnF4VJa4MfJrzwQwsX7MTkakWa3qLbzgfNW4Nq7P6qV9CAqmB7FxbAGG3N29z3`

### Build / test / deploy

```bash
# Restore deploy keypair if target/ was cleaned
mkdir -p target/deploy
cp keys/scholarfi_school_leaderboard-keypair.json \
  target/deploy/scholarfi_school_leaderboard-keypair.json

anchor build
cargo test -p scholarfi-school-leaderboard

# Fund ~/.config/solana/id.json on Devnet, then:
solana program deploy target/deploy/scholarfi_school_leaderboard.so \
  --program-id target/deploy/scholarfi_school_leaderboard-keypair.json \
  --url https://api.devnet.solana.com
```

Backend smoke test (from `scholarfi-back`):

```bash
node ace school-score:devnet
```

Spec: see `scholarfi/proposals/sas-school-leaderboard-accounts.md`.
