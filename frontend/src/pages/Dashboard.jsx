import { useState, useEffect } from "react"
import { useAuth } from "../context/AuthContext"
import { api } from "../api/client"
import { Card, CardHeader, CardTitle, CardContent, CardDescription } from "../components/ui/card"
import { Badge } from "../components/ui/badge"
import { Button } from "../components/ui/button"

export default function Dashboard() {
  const { token, user, workspace, wallet, logout } = useAuth()
  const [health, setHealth] = useState(null)
  const [rulesCount, setRulesCount] = useState(null)
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    const load = async () => {
      try {
        const h = await api.health()
        setHealth(h)

        if (workspace?.id) {
          const r = await api.listRules(token, workspace.id)
          setRulesCount(Array.isArray(r.rules) ? r.rules.length : 0)
        }
      } catch (err) {
        console.error(err)
      } finally {
        setLoading(false)
      }
    }
    load()
  }, [token, workspace])

  return (
    <div className="min-h-screen bg-background">
      {/* Navbar */}
      <nav className="border-b bg-card px-6 py-4 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 bg-primary rounded-full flex items-center justify-center">
            <span className="text-primary-foreground text-sm font-bold">S</span>
          </div>
          <span className="font-semibold text-foreground">Stellar Automation</span>
        </div>
        <div className="flex items-center gap-4">
          <span className="text-sm text-muted-foreground truncate max-w-[200px]">
            {user?.stellar_address}
          </span>
          <Button variant="outline" size="sm" onClick={logout}>Disconnect</Button>
        </div>
      </nav>

      <div className="max-w-6xl mx-auto px-6 py-8 space-y-6">

        {/* Status bar */}
        <div className="flex items-center gap-2">
          <div className={`w-2 h-2 rounded-full ${health?.status === "ok" ? "bg-green-500" : "bg-red-500"}`} />
          <span className="text-sm text-muted-foreground">
            Engine {health?.status === "ok" ? "online" : "offline"}
          </span>
        </div>

        {/* Stats */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <Card>
            <CardHeader className="pb-2">
              <CardDescription>Active Rules</CardDescription>
              <CardTitle className="text-3xl">
                {loading ? "—" : rulesCount ?? 0}
              </CardTitle>
            </CardHeader>
          </Card>
          <Card>
            <CardHeader className="pb-2">
              <CardDescription>Workspace</CardDescription>
              <CardTitle className="text-lg truncate">
                {workspace?.name ?? "—"}
              </CardTitle>
            </CardHeader>
          </Card>
          <Card>
            <CardHeader className="pb-2">
              <CardDescription>Network</CardDescription>
              <CardTitle className="text-3xl">
                <Badge variant="secondary">Testnet</Badge>
              </CardTitle>
            </CardHeader>
          </Card>
        </div>

        {/* Wallet info */}
        {wallet && (
          <Card>
            <CardHeader>
              <CardTitle>Automation Wallet</CardTitle>
              <CardDescription>Your engine uses this wallet to execute rules</CardDescription>
            </CardHeader>
            <CardContent className="space-y-2">
              <div className="flex items-center justify-between rounded-lg bg-muted px-4 py-3">
                <span className="text-xs text-muted-foreground">Public Key</span>
                <span className="text-xs font-mono">{wallet.public_key}</span>
              </div>
              <div className="flex items-center justify-between rounded-lg bg-muted px-4 py-3">
                <span className="text-xs text-muted-foreground">Kind</span>
                <Badge variant="outline">{wallet.kind}</Badge>
              </div>
            </CardContent>
          </Card>
        )}

        {/* Quick actions */}
        <Card>
          <CardHeader>
            <CardTitle>Quick Actions</CardTitle>
            <CardDescription>Common automation tasks</CardDescription>
          </CardHeader>
          <CardContent className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {[
              { label: "Balance Guard", desc: "Auto top-up when XLM drops below threshold", tag: "Most Popular" },
              { label: "Auto Save Split", desc: "Move % of every payment to savings wallet", tag: "Wallets" },
              { label: "Treasury Sweep", desc: "Move excess funds to treasury daily", tag: "B2B" },
              { label: "Scheduled Payout", desc: "Pay suppliers every Friday automatically", tag: "Ops" },
            ].map((action) => (
              <div key={action.label} className="flex items-start justify-between rounded-lg border p-4 hover:bg-accent cursor-pointer transition-colors">
                <div>
                  <p className="font-medium text-sm">{action.label}</p>
                  <p className="text-xs text-muted-foreground mt-1">{action.desc}</p>
                </div>
                <Badge variant="outline" className="ml-2 shrink-0 text-xs">{action.tag}</Badge>
              </div>
            ))}
          </CardContent>
        </Card>
      </div>
    </div>
  )
}
