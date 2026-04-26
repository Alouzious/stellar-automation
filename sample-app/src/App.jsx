import { useState } from "react"

const BASE_URL = import.meta.env.VITE_API_URL || "http://localhost:3001"

async function apiRequest(method, path, body = null, token = null) {
  const headers = { "Content-Type": "application/json" }
  if (token) headers["Authorization"] = `Bearer ${token}`
  const res = await fetch(`${BASE_URL}${path}`, {
    method,
    headers,
    body: body ? JSON.stringify(body) : null,
  })
  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: `HTTP ${res.status}` }))
    throw new Error(err.error || `HTTP ${res.status}`)
  }
  return res.json()
}

const DEMO_RULES = [
  {
    id: "balance-guard",
    name: "Balance Guard",
    description: "Auto top-up when XLM drops below 5 XLM",
    icon: "🛡️",
    tag: "Most Important",
    tagColor: "bg-blue-500",
    trigger_type: "balance.low",
    condition: { op: "lt", left: "automation_balance", right: "5.0" },
    action: { type: "topup.from_income", percent: "4.0", targetBalance: "20.0" },
    cooldown_secs: 300,
  },
  {
    id: "auto-save",
    name: "Auto Save Split",
    description: "Move 20% of every payment to savings, 4% to fee reserve",
    icon: "💰",
    tag: "Wallets",
    tagColor: "bg-green-500",
    trigger_type: "payment.received",
    condition: { op: "gt", left: "amount", right: "0" },
    action: { type: "split.transfer", transfers: [
      { destination: "savings", percent: "20.0" },
      { destination: "fee_reserve", percent: "4.0" },
    ]},
    cooldown_secs: 0,
  },
  {
    id: "treasury-sweep",
    name: "Treasury Sweep",
    description: "Move excess funds to treasury when balance exceeds 1000 XLM",
    icon: "🏦",
    tag: "B2B",
    tagColor: "bg-purple-500",
    trigger_type: "balance.low",
    condition: { op: "gt", left: "wallet_balance", right: "1000.0" },
    action: { type: "treasury.sweep", destination: "treasury" },
    cooldown_secs: 86400,
  },
]

function StatusDot({ ok }) {
  return (
    <div className={`w-2 h-2 rounded-full ${ok ? "bg-green-400" : "bg-red-400"} animate-pulse`} />
  )
}

export default function App() {
  const [health, setHealth] = useState(null)
  const [checking, setChecking] = useState(false)
  const [session, setSession] = useState(null)
  const [address, setAddress] = useState("")
  const [connecting, setConnecting] = useState(false)
  const [results, setResults] = useState({})
  const [loading, setLoading] = useState({})

  const checkHealth = async () => {
    setChecking(true)
    try {
      const h = await apiRequest("GET", "/health")
      setHealth(h)
    } catch {
      setHealth({ status: "error" })
    } finally {
      setChecking(false)
    }
  }

  const connect = async () => {
    if (!address.trim()) return
    setConnecting(true)
    try {
      const { challenge } = await apiRequest("POST", "/v1/auth/challenge", { stellar_address: address })
      const result = await apiRequest("POST", "/v1/auth/verify", {
        stellar_address: address,
        signature: "placeholder",
        challenge,
      })
      setSession(result)
    } catch (e) {
      alert(e.message)
    } finally {
      setConnecting(false)
    }
  }

  const deployRule = async (demo) => {
    if (!session) { alert("Connect wallet first"); return }
    setLoading((l) => ({ ...l, [demo.id]: true }))
    setResults((r) => ({ ...r, [demo.id]: null }))
    try {
      const rule = await apiRequest("POST", "/v1/rules", {
        workspace_id: session.workspace.id,
        wallet_id: session.wallet.id,
        name: demo.name,
        trigger_type: demo.trigger_type,
        condition: demo.condition,
        action: demo.action,
        cooldown_secs: demo.cooldown_secs,
      }, session.token)
      setResults((r) => ({ ...r, [demo.id]: { ok: true, id: rule.id } }))
    } catch (e) {
      setResults((r) => ({ ...r, [demo.id]: { ok: false, error: e.message } }))
    } finally {
      setLoading((l) => ({ ...l, [demo.id]: false }))
    }
  }

  return (
    <div className="min-h-screen p-8 max-w-4xl mx-auto">
      <div className="mb-10">
        <div className="flex items-center gap-3 mb-2">
          <div className="w-10 h-10 bg-blue-600 rounded-xl flex items-center justify-center font-bold text-lg">S</div>
          <div>
            <h1 className="text-2xl font-bold text-white">Stellar Automation</h1>
            <p className="text-slate-400 text-sm">Sample App — Design Partner Demo</p>
          </div>
        </div>
      </div>

      {/* Health */}
      <div className="rounded-xl border border-slate-700 bg-slate-800 p-5 mb-6">
        <div className="flex items-center justify-between">
          <div>
            <p className="text-sm font-medium text-slate-300">Engine Status</p>
            <div className="flex items-center gap-2 mt-1">
              {health && <StatusDot ok={health.status === "ok"} />}
              <span className="text-xs text-slate-400">
                {health ? (health.status === "ok" ? `Online — v${health.version}` : "Engine offline") : "Not checked yet"}
              </span>
            </div>
          </div>
          <button onClick={checkHealth} disabled={checking}
            className="px-4 py-2 rounded-lg bg-slate-700 hover:bg-slate-600 text-sm font-medium transition-colors disabled:opacity-50">
            {checking ? "Checking..." : "Check Health"}
          </button>
        </div>
      </div>

      {/* Wallet */}
      <div className="rounded-xl border border-slate-700 bg-slate-800 p-5 mb-6">
        <p className="text-sm font-medium text-slate-300 mb-3">
          {session ? "✅ Connected" : "Connect Wallet"}
        </p>
        {!session ? (
          <div className="flex gap-3">
            <input
              className="flex-1 rounded-lg border border-slate-600 bg-slate-700 px-3 py-2 text-sm text-white placeholder:text-slate-400 focus:outline-none focus:ring-2 focus:ring-blue-500"
              placeholder="Enter your Stellar address (G...)"
              value={address}
              onChange={(e) => setAddress(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && connect()}
            />
            <button onClick={connect} disabled={connecting || !address.trim()}
              className="px-4 py-2 rounded-lg bg-blue-600 hover:bg-blue-500 text-sm font-medium transition-colors disabled:opacity-50">
              {connecting ? "Connecting..." : "Connect"}
            </button>
          </div>
        ) : (
          <div className="flex items-center justify-between">
            <div>
              <p className="text-xs font-mono text-slate-400 truncate">{address}</p>
              <p className="text-xs text-slate-500 mt-1">Workspace: {session.workspace?.name}</p>
            </div>
            <button onClick={() => { setSession(null); setAddress("") }}
              className="text-xs text-slate-400 hover:text-red-400 transition-colors ml-4">
              Disconnect
            </button>
          </div>
        )}
      </div>

      {/* Rules */}
      <div className="mb-4">
        <h2 className="text-lg font-semibold text-white">Demo Automation Rules</h2>
        <p className="text-slate-400 text-sm mt-1">Click any rule to deploy it via the engine API</p>
      </div>

      <div className="space-y-4">
        {DEMO_RULES.map((demo) => (
          <div key={demo.id} className="rounded-xl border border-slate-700 bg-slate-800 p-5">
            <div className="flex items-start justify-between">
              <div className="flex items-start gap-4">
                <div className="text-3xl">{demo.icon}</div>
                <div>
                  <div className="flex items-center gap-2 mb-1">
                    <span className="font-semibold text-white">{demo.name}</span>
                    <span className={`text-xs px-2 py-0.5 rounded-full text-white ${demo.tagColor}`}>{demo.tag}</span>
                  </div>
                  <p className="text-sm text-slate-400">{demo.description}</p>
                  <div className="mt-3 rounded-lg bg-slate-900 px-3 py-2">
                    <p className="text-xs font-mono text-slate-400">
                      trigger: <span className="text-blue-400">{demo.trigger_type}</span>
                      {" · "}
                      cooldown: <span className="text-green-400">{demo.cooldown_secs}s</span>
                    </p>
                  </div>
                  {results[demo.id] && (
                    <div className={`mt-2 text-xs px-3 py-2 rounded-lg ${results[demo.id].ok ? "bg-green-900/40 text-green-400" : "bg-red-900/40 text-red-400"}`}>
                      {results[demo.id].ok ? `✓ Rule created — ID: ${results[demo.id].id}` : `✗ ${results[demo.id].error}`}
                    </div>
                  )}
                </div>
              </div>
              <button onClick={() => deployRule(demo)} disabled={loading[demo.id]}
                className="shrink-0 ml-4 px-4 py-2 rounded-lg bg-blue-600 hover:bg-blue-500 text-sm font-medium transition-colors disabled:opacity-50">
                {loading[demo.id] ? "Deploying..." : "Deploy Rule"}
              </button>
            </div>
          </div>
        ))}
      </div>

      <div className="mt-10 text-center text-xs text-slate-500">
        Stellar Automation Engine · Testnet · Design Partner Preview
      </div>
    </div>
  )
}
