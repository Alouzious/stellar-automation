export type Network = "testnet" | "mainnet"

export type TriggerType =
  | "balance.low"
  | "payment.received"
  | "schedule"
  | "contract.event"

export type RuleStatus = "active" | "paused" | "disabled"

export type ExecutionStatus =
  | "pending"
  | "simulating"
  | "submitted"
  | "success"
  | "failed"

export interface Wallet {
  id: string
  workspace_id: string
  public_key: string
  kind: "primary" | "automation" | "contract_account"
  network: Network
  status: string
  created_at: string
}

export interface WalletBalance {
  wallet_id: string
  available_xlm: string
  reserve_floor_xlm: string
  target_reserve_xlm: string
  last_synced_at: string
}

export interface RuleCondition {
  op: "gt" | "lt" | "gte" | "lte" | "eq" | "neq" | "and" | "or"
  left: string
  right: string | number
  conditions?: RuleCondition[]
}

export interface RuleAction {
  type:
    | "topup.from_income"
    | "split.transfer"
    | "treasury.sweep"
    | "scheduled.payout"
    | "contract.call"
  percent?: string
  targetBalance?: string
  transfers?: { destination: string; percent: string }[]
  [key: string]: unknown
}

export interface Rule {
  id: string
  workspace_id: string
  wallet_id: string
  name: string
  trigger_type: TriggerType
  condition: RuleCondition
  action: RuleAction
  priority: number
  cooldown_secs: number
  status: RuleStatus
  created_at: string
  updated_at: string
}

export interface CreateRuleInput {
  workspace_id: string
  wallet_id: string
  name: string
  trigger_type: TriggerType
  condition: RuleCondition
  action: RuleAction
  cooldown_secs?: number
}

export interface Execution {
  id: string
  rule_id: string
  event_id?: string
  idempotency_key: string
  status: ExecutionStatus
  tx_hash?: string
  fee_xlm?: string
  error_code?: string
  error_message?: string
  started_at: string
  finished_at?: string
}

export interface AuthSession {
  token: string
  user: {
    id: string
    stellar_address: string
  }
}

export interface StellarAutomationConfig {
  baseUrl: string
  network?: Network
  token?: string
}
