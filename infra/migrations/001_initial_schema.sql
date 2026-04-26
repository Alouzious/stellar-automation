-- ── Users ─────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS users (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  stellar_address VARCHAR(56) NOT NULL UNIQUE,
  email VARCHAR(255),
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Workspaces ────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS workspaces (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  owner_user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name VARCHAR(255) NOT NULL,
  plan VARCHAR(50) NOT NULL DEFAULT 'free',
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Wallets ───────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS wallets (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  public_key VARCHAR(56) NOT NULL,
  kind VARCHAR(30) NOT NULL DEFAULT 'primary', -- primary | automation | contract_account
  network VARCHAR(20) NOT NULL DEFAULT 'testnet',
  custody_mode VARCHAR(30) NOT NULL DEFAULT 'managed',
  status VARCHAR(20) NOT NULL DEFAULT 'active',
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Wallet Balances ───────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS wallet_balances (
  wallet_id UUID PRIMARY KEY REFERENCES wallets(id) ON DELETE CASCADE,
  available_xlm NUMERIC(20, 7) NOT NULL DEFAULT 0,
  reserve_floor_xlm NUMERIC(20, 7) NOT NULL DEFAULT 5,
  target_reserve_xlm NUMERIC(20, 7) NOT NULL DEFAULT 20,
  last_synced_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Rules ─────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS rules (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  wallet_id UUID NOT NULL REFERENCES wallets(id) ON DELETE CASCADE,
  name VARCHAR(255) NOT NULL,
  trigger_type VARCHAR(50) NOT NULL, -- balance.low | payment.received | schedule | contract.event
  condition_jsonb JSONB NOT NULL DEFAULT '{}',
  action_jsonb JSONB NOT NULL DEFAULT '{}',
  priority INTEGER NOT NULL DEFAULT 0,
  cooldown_secs INTEGER NOT NULL DEFAULT 300,
  status VARCHAR(20) NOT NULL DEFAULT 'active', -- active | paused | disabled
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Event Cursors ─────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS event_cursors (
  source VARCHAR(50) PRIMARY KEY, -- horizon | rpc
  cursor TEXT NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Ingested Events ───────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS events_ingested (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  source VARCHAR(50) NOT NULL,
  foreign_id TEXT NOT NULL,
  dedupe_key TEXT NOT NULL UNIQUE,
  topic VARCHAR(100) NOT NULL,
  payload_jsonb JSONB NOT NULL DEFAULT '{}',
  occurred_at TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Executions ────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS executions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  rule_id UUID NOT NULL REFERENCES rules(id) ON DELETE CASCADE,
  event_id UUID REFERENCES events_ingested(id),
  idempotency_key TEXT NOT NULL UNIQUE,
  status VARCHAR(20) NOT NULL DEFAULT 'pending', -- pending | simulating | submitted | success | failed
  simulation_jsonb JSONB,
  tx_hash VARCHAR(64),
  fee_xlm NUMERIC(20, 7),
  error_code VARCHAR(100),
  error_message TEXT,
  started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  finished_at TIMESTAMPTZ
);

-- ── Topup Policies ────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS topup_policies (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  wallet_id UUID NOT NULL REFERENCES wallets(id) ON DELETE CASCADE,
  min_balance_xlm NUMERIC(20, 7) NOT NULL DEFAULT 5,
  target_balance_xlm NUMERIC(20, 7) NOT NULL DEFAULT 20,
  source_rule_jsonb JSONB NOT NULL DEFAULT '{}',
  status VARCHAR(20) NOT NULL DEFAULT 'active',
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Webhooks ──────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS webhooks (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  url TEXT NOT NULL,
  secret TEXT NOT NULL,
  subscribed_events TEXT[] NOT NULL DEFAULT '{}',
  status VARCHAR(20) NOT NULL DEFAULT 'active',
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── API Keys ──────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS api_keys (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  prefix VARCHAR(20) NOT NULL,
  hash TEXT NOT NULL,
  last_used_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Audit Logs ────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS audit_logs (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  workspace_id UUID REFERENCES workspaces(id) ON DELETE SET NULL,
  actor VARCHAR(255),
  action VARCHAR(100) NOT NULL,
  object_type VARCHAR(100),
  object_id UUID,
  metadata_jsonb JSONB DEFAULT '{}',
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Indexes ───────────────────────────────────────────────────────────────
CREATE INDEX idx_rules_workspace ON rules(workspace_id);
CREATE INDEX idx_rules_wallet ON rules(wallet_id);
CREATE INDEX idx_rules_status ON rules(status);
CREATE INDEX idx_rules_trigger_type ON rules(trigger_type);
CREATE INDEX idx_executions_rule ON executions(rule_id);
CREATE INDEX idx_executions_status ON executions(status);
CREATE INDEX idx_events_dedupe ON events_ingested(dedupe_key);
CREATE INDEX idx_events_topic ON events_ingested(topic);
CREATE INDEX idx_audit_workspace ON audit_logs(workspace_id);
CREATE INDEX idx_audit_created ON audit_logs(created_at);
