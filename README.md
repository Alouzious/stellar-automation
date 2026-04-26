# ⬡ Stellar Automation Engine

> Set rules for Stellar payments and contract actions, and let the engine execute them automatically while it protects and refills the automation balance.

A production-grade automation engine for developers and fintech teams building on Stellar. Instead of writing custom bots, cron jobs, and glue code for every project, you define rules once and the engine handles the rest — safely, reliably, with a full audit trail.

**Live on Testnet** · Built in Uganda 🇺🇬 · East Africa first

---

## What Problem This Solves

Every team building a Stellar wallet or payment app ends up writing the same backend code:

- Scripts to watch wallet balances and top them up when they run low
- Cron jobs to split incoming payments between savings and fee reserves
- Manual processes to make sure there's always enough XLM to cover fees
- Custom event listeners for Soroban contract events

This is repetitive, fragile, and not the core product. The Stellar Smart Automation Engine packages that layer so teams can focus on their actual product.

---

## Architecture

```
┌─────────────────────────────────────────────────────┐
│                   Client Layer                       │
│         Dashboard (React)  ·  TypeScript SDK        │
└──────────────────────┬──────────────────────────────┘
                       │ REST API
┌──────────────────────▼──────────────────────────────┐
│                  Control Plane                       │
│              Rust + Axum API Server                  │
│         Wallet Auth · Rules CRUD · Webhooks          │
└──────┬───────────────────────────┬──────────────────┘
       │                           │
┌──────▼──────┐           ┌────────▼────────┐
│  Postgres   │           │     Redis       │
│  (Neon)     │           │    Streams      │
│  Rules      │           │    Queues       │
│  Executions │           │    Scheduler    │
│  Events     │           └────────┬────────┘
└─────────────┘                    │
                       ┌───────────▼──────────────┐
                       │      Worker Plane         │
                       │  Horizon Ingestor         │
                       │  RPC Event Ingestor       │
                       │  Rule Evaluator           │
                       │  Execution Worker         │
                       │  Retry / Scheduler        │
                       │  Notifier / Webhooks      │
                       └───────────┬──────────────┘
                                   │
                       ┌───────────▼──────────────┐
                       │      Stellar Layer        │
                       │  Horizon API              │
                       │  Stellar RPC              │
                       │  Soroban Contracts        │
                       │  Automation Wallet        │
                       └──────────────────────────┘
```

The key design decision: **keep rules and execution state off-chain in Postgres**. Stellar is used for what it's good at — authorizing and settling transactions. Everything else lives in a database we control.

---

## Tech Stack

| Layer | Technology | Why |
|-------|-----------|-----|
| Backend API | Rust + Axum + Tokio | Memory safety, async concurrency, financial-grade reliability |
| Database | PostgreSQL | Transactions, constraints, JSONB for rule DSL, idempotency keys |
| Queue | Redis Streams | At-least-once delivery, consumer groups, delayed retries |
| Frontend | React + Vite + Tailwind | Fast dev dashboard, clean component model |
| UI Components | shadcn/ui style | Accessible, composable, no runtime overhead |
| SDK | TypeScript | Fastest adoption for wallet teams and JS/TS apps |
| Smart Contracts | Soroban (Rust) | Native contract auth, spend caps, programmable permissions |
| Chain Access | Horizon + Stellar RPC | Balance/history on one side, contract simulate/submit on the other |
| Local Dev | Docker Compose | Postgres + Redis + admin UIs in one command |

---

## Project Structure

```
stellar-automation/
├── backend/                  # Rust workspace — the engine
│   └── crates/
│       ├── api/              # Axum HTTP server, routes, handlers
│       ├── workers/          # Ingestor, evaluator, executor, notifier
│       ├── rule-engine/      # DSL evaluator and action planner
│       ├── stellar-client/   # Horizon + RPC wrappers
│       ├── db/               # SQLx queries and migrations runner
│       ├── queue/            # Redis Streams producer/consumer
│       ├── types/            # Shared domain types (Rule, Execution, Event)
│       └── config/           # Env config loader
│
├── contracts/                # Soroban smart contracts
│   └── crates/
│       ├── automation-wallet/ # Spend caps, operator auth, rule registry
│       └── fee-sponsor/       # Fee sponsorship tracking
│
├── frontend/                 # React + Vite dashboard
│   └── src/
│       ├── api/              # API client
│       ├── components/       # UI components + layout
│       ├── context/          # Auth context (token, workspace, wallet)
│       └── pages/            # Login, Dashboard, Rules, Executions
│
├── sdk/                      # TypeScript SDK for developers
│   └── src/
│       ├── client.ts         # Main StellarAutomation class
│       ├── types.ts          # Full type definitions
│       └── index.ts          # Public exports
│
├── infra/                    # Docker, migrations, env config
│   ├── docker-compose.yml    # Postgres + Redis + admin UIs
│   ├── migrations/           # SQL migration files
│   └── .env.example          # All required env vars
│
├── sample-app/               # Demo app showing SDK integration
└── assets/                   # Logos and images
```

---

## Core Concepts

### Rules
A rule is the fundamental unit. It has three parts:

```json
{
  "trigger_type": "balance.low",
  "condition": {
    "op": "lt",
    "left": "automation_balance",
    "right": "5.0"
  },
  "action": {
    "type": "topup.from_income",
    "percent": "4.0",
    "targetBalance": "20.0"
  }
}
```

**Trigger types:** `balance.low` · `payment.received` · `schedule` · `contract.event`

**Action types:** `topup.from_income` · `split.transfer` · `treasury.sweep` · `scheduled.payout` · `contract.call`

### Execution Safety
Every execution follows this path before touching the network:

1. Load execution plan, verify idempotency key (never fire twice)
2. Simulate transaction via Stellar RPC
3. Capture required auth entries and minimum fee
4. Sign and submit
5. Persist receipt — tx hash, fee paid, outcome, timestamp

If simulation fails, nothing is submitted. If a worker crashes and retries, the idempotency key prevents double execution.

### Balance Protection
The engine maintains a reserve of XLM to cover fees. When the balance drops below the floor, it pauses new executions and alerts. The balance guard rule is the wedge feature — it's the first thing every team turns on.

---

## Getting Started

### Prerequisites
- Rust (latest stable) — [rustup.rs](https://rustup.rs)
- Node.js 18+
- Docker + Docker Compose
- `sqlx-cli` — installed below

### 1. Clone and setup

```bash
git clone https://github.com/Alouzious/stellar-automation.git
cd stellar-automation
cp infra/.env.example .env
```

### 2. Start infrastructure

```bash
cd infra
docker compose up -d
docker compose ps   # verify all containers healthy
```

This starts:
- Postgres on `localhost:5432`
- Redis on `localhost:6379`
- Redis Commander UI on `localhost:8081`

### 3. Run database migrations

```bash
cd backend
export DATABASE_URL=postgres://stellar_user:stellar_pass@localhost:5432/stellar_automation
cargo install sqlx-cli --no-default-features --features postgres
sqlx database create
sqlx migrate run --source ../infra/migrations
```

### 4. Start the backend API

```bash
cd backend
export DATABASE_URL=postgres://stellar_user:stellar_pass@localhost:5432/stellar_automation
export REDIS_URL=redis://localhost:6379
export JWT_SECRET=change_this_in_production
export API_PORT=3001
export STELLAR_NETWORK=testnet
export STELLAR_RPC_URL=https://soroban-testnet.stellar.org
export HORIZON_URL=https://horizon-testnet.stellar.org

cargo run --bin api
```

You should see:
```
INFO db: Connected to Postgres
INFO db: Migrations ran successfully
INFO api: API server running on http://0.0.0.0:3001
```

### 5. Start the frontend dashboard

```bash
cd frontend
echo "VITE_API_URL=http://localhost:3001" > .env
npm install
npm run dev
# Opens at http://localhost:5173
```

### 6. (Optional) Start the sample app

```bash
cd sample-app
echo "VITE_API_URL=http://localhost:3001" > .env
npm install
npm run dev -- --port 5174
# Opens at http://localhost:5174
```

### Verify everything is working

```bash
curl http://localhost:3001/health
# {"status":"ok","db":"ok","version":"0.1.0"}
```

---

## API Reference

### Auth
| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/v1/auth/challenge` | Get a challenge string to sign |
| POST | `/v1/auth/verify` | Verify signature, get JWT + workspace + wallet |
| GET | `/v1/me` | Current user info |

### Wallets
| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/v1/wallets` | Attach or create automation wallet |
| GET | `/v1/wallets` | List wallets in workspace |
| GET | `/v1/wallets/:id` | Wallet metadata |
| GET | `/v1/wallets/:id/balance` | Balance + reserve floor state |

### Rules
| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/v1/rules` | Create rule |
| GET | `/v1/rules?workspace_id=` | List rules |
| GET | `/v1/rules/:id` | Rule detail |
| PATCH | `/v1/rules/:id` | Update rule |
| POST | `/v1/rules/:id/pause` | Pause rule |
| POST | `/v1/rules/:id/resume` | Resume rule |
| POST | `/v1/rules/:id/test` | Dry-run against sample event |
| DELETE | `/v1/rules/:id` | Delete rule |

### Executions
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/v1/executions` | List execution history |
| GET | `/v1/executions/:id` | Execution detail with tx hash and logs |

---

## SDK Usage

Install the SDK in your project:

```bash
npm install @stellar-automation/sdk
```

Basic usage:

```typescript
import { StellarAutomation } from "@stellar-automation/sdk"

const client = new StellarAutomation({
  baseUrl: "https://api.yourengine.com",
  network: "testnet",
})

// Authenticate with wallet challenge/verify flow
const { challenge } = await client.auth.challenge(walletAddress)
const session = await client.auth.verify(walletAddress, signature, challenge)
client.setToken(session.token)

// Create a balance guard rule
await client.rules.create({
  workspace_id: session.workspace.id,
  wallet_id: session.wallet.id,
  name: "Protect automation balance",
  trigger_type: "balance.low",
  condition: { op: "lt", left: "automation_balance", right: "5.0" },
  action: {
    type: "topup.from_income",
    percent: "4.0",
    targetBalance: "20.0",
  },
  cooldown_secs: 300,
})

// Create an auto-save split rule
await client.rules.create({
  workspace_id: session.workspace.id,
  wallet_id: session.wallet.id,
  name: "Auto-save 20% of every payment",
  trigger_type: "payment.received",
  condition: { op: "gt", left: "amount", right: "0" },
  action: {
    type: "split.transfer",
    transfers: [
      { destination: "savings", percent: "20.0" },
      { destination: "fee_reserve", percent: "4.0" },
    ],
  },
})

// List executions
const { executions } = await client.executions.list()
console.log(`${executions.length} executions logged`)
```

---

## Smart Contracts

The Soroban contracts provide the trust layer for mainnet automation.

### automation-wallet
Manages spend caps, operator authorization, and rule registration on-chain.

```bash
cd contracts
cargo test
# running 4 tests
# test test::test_initialize ... ok
# test test::test_pause_unpause ... ok
# test test::test_add_operator ... ok
# test test::test_spend_cap ... ok
```

Key features:
- **Spend caps** — max XLM per transaction and per day
- **Operator model** — your backend engine signs as an authorized operator
- **Kill switch** — admin can pause all executions instantly
- **Rule registry** — on-chain record of which rules are enabled

### fee-sponsor
Tracks fee sponsorship so users don't need XLM to pay network fees.

### Build for deployment
```bash
cd contracts
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
```

---

## Roadmap

### Now (MVP) ✅
- Rule CRUD with condition/action DSL
- Auth with wallet challenge/verify
- Auto workspace + wallet creation on login
- Execution logging
- Balance protection primitives
- TypeScript SDK
- Soroban contracts with spend caps

### Next (Testnet Pilots)
- [ ] Freighter wallet real signature verification
- [ ] Horizon ingestor — watch live testnet payments
- [ ] Rule evaluator worker running continuously
- [ ] Real execution worker with Stellar RPC simulate + submit
- [ ] Webhook delivery for execution events
- [ ] Execution history in dashboard

### Later (Mainnet)
- [ ] Smart account delegation (non-custodial)
- [ ] Rule templates marketplace
- [ ] Multi-workspace team support
- [ ] ZK execution receipts for verifiable automation
- [ ] Cross-chain read adapters

---

## Contributing

Contributions are welcome, especially from developers building on Stellar or working in East African fintech.

### How to contribute

1. Fork the repository
2. Create a feature branch: `git checkout -b feat/your-feature-name`
3. Make your changes
4. Run tests:
   ```bash
   # Backend
   cd backend && cargo test
   
   # Contracts
   cd contracts && cargo test
   
   # SDK
   cd sdk && npm run build
   ```
5. Commit with a clear message: `git commit -m "feat: describe what you added"`
6. Push and open a Pull Request

### Good first issues to work on
- [ ] Implement real Ed25519 signature verification in the auth handler
- [ ] Add Freighter wallet connect to the frontend
- [ ] Write the Horizon ingestor polling loop
- [ ] Add pagination to the rules and executions list endpoints
- [ ] Add input validation to the rule create handler
- [ ] Write tests for the rule evaluator conditions
- [ ] Add a dry-run endpoint that simulates a rule against a sample event
- [ ] Build the webhook delivery worker
- [ ] Add a balance dashboard showing XLM reserve levels

### Code style
- Rust: run `cargo fmt` and `cargo clippy` before committing
- TypeScript: keep types strict, no `any`
- React: functional components only, hooks for state

### Areas that need the most help
- **Stellar integration** — anyone with Stellar/Soroban experience can help wire up the real execution path
- **East Africa context** — if you're building mobile money or fintech in the region, your product feedback is extremely valuable
- **Security review** — the key management and signing flow needs eyes before mainnet

---

## Environment Variables

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `DATABASE_URL` | ✅ | — | Postgres connection string |
| `REDIS_URL` | ✅ | `redis://localhost:6379` | Redis connection |
| `JWT_SECRET` | ✅ | — | Secret for JWT signing |
| `API_PORT` | ❌ | `8080` | API server port |
| `STELLAR_NETWORK` | ❌ | `testnet` | `testnet` or `mainnet` |
| `STELLAR_RPC_URL` | ❌ | Testnet RPC | Soroban RPC endpoint |
| `HORIZON_URL` | ❌ | Testnet Horizon | Horizon API endpoint |
| `AUTOMATION_WALLET_PUBLIC_KEY` | ❌ | — | Engine signing wallet |
| `AUTOMATION_WALLET_SECRET_KEY` | ❌ | — | Engine signing key (use KMS in prod) |
| `MIN_AUTOMATION_BALANCE_XLM` | ❌ | `5` | Pause threshold |
| `TARGET_AUTOMATION_BALANCE_XLM` | ❌ | `20` | Top-up target |
| `MAX_EXECUTION_RETRIES` | ❌ | `3` | Retry attempts before failing |
| `WEBHOOK_SIGNING_SECRET` | ❌ | — | HMAC secret for webhook payloads |

---

## License

MIT — see [LICENSE](LICENSE)

---

## Built by

[@Alouzious](https://github.com/Alouzious) — Kabale, Uganda 🇺🇬

Building payment automation infrastructure for East Africa's growing digital finance ecosystem.

---

*Stellar Automation Engine — Where rules run so you don't have to.*
