import type {
  StellarAutomationConfig,
  AuthSession,
  Wallet,
  WalletBalance,
  Rule,
  CreateRuleInput,
  Execution,
  Network,
} from "./types"

export class StellarAutomation {
  private baseUrl: string
  private network: Network
  private token?: string

  constructor(config: StellarAutomationConfig) {
    this.baseUrl = config.baseUrl.replace(/\/$/, "")
    this.network = config.network ?? "testnet"
    this.token = config.token
  }

  private async request<T>(
    method: string,
    path: string,
    body?: unknown
  ): Promise<T> {
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
    }
    if (this.token) {
      headers["Authorization"] = `Bearer ${this.token}`
    }

    const res = await fetch(`${this.baseUrl}${path}`, {
      method,
      headers,
      body: body ? JSON.stringify(body) : undefined,
    })

    if (!res.ok) {
      const err = await res.json().catch(() => ({ error: `HTTP ${res.status}` }))
      throw new Error((err as { error: string }).error)
    }

    return res.json() as Promise<T>
  }

  setToken(token: string): void {
    this.token = token
  }

  // ── Auth ────────────────────────────────────────────────────────────────

  readonly auth = {
    challenge: (stellar_address: string) =>
      this.request<{ challenge: string }>("POST", "/v1/auth/challenge", {
        stellar_address,
      }),

    verify: (
      stellar_address: string,
      signature: string,
      challenge: string
    ) =>
      this.request<AuthSession>("POST", "/v1/auth/verify", {
        stellar_address,
        signature,
        challenge,
      }),

    me: () => this.request<{ id: string; stellar_address: string }>("GET", "/v1/me"),
  }

  // ── Wallets ─────────────────────────────────────────────────────────────

  readonly wallets = {
    create: (data: {
      workspace_id: string
      public_key: string
      kind?: "primary" | "automation" | "contract_account"
      network?: Network
    }) => this.request<Wallet>("POST", "/v1/wallets", data),

    list: () => this.request<{ wallets: Wallet[] }>("GET", "/v1/wallets"),

    get: (id: string) =>
      this.request<Wallet>("GET", `/v1/wallets/${id}`),

    balance: (id: string) =>
      this.request<WalletBalance>("GET", `/v1/wallets/${id}/balance`),
  }

  // ── Rules ────────────────────────────────────────────────────────────────

  readonly rules = {
    create: (input: CreateRuleInput) =>
      this.request<Rule>("POST", "/v1/rules", input),

    list: () => this.request<{ rules: Rule[] }>("GET", "/v1/rules"),

    get: (id: string) => this.request<Rule>("GET", `/v1/rules/${id}`),

    pause: (id: string) =>
      this.request<{ status: string }>("POST", `/v1/rules/${id}/pause`),

    resume: (id: string) =>
      this.request<{ status: string }>("POST", `/v1/rules/${id}/resume`),

    delete: (id: string) =>
      this.request<{ deleted: boolean }>("DELETE", `/v1/rules/${id}`),

    test: (id: string) =>
      this.request<{ result: unknown }>("POST", `/v1/rules/${id}/test`),
  }

  // ── Executions ───────────────────────────────────────────────────────────

  readonly executions = {
    list: () =>
      this.request<{ executions: Execution[] }>("GET", "/v1/executions"),

    get: (id: string) =>
      this.request<Execution>("GET", `/v1/executions/${id}`),
  }

  // ── Health ───────────────────────────────────────────────────────────────

  readonly health = {
    check: () =>
      this.request<{ status: string; db: string; version: string }>(
        "GET",
        "/health"
      ),
  }
}
