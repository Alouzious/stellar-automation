import { useState, useEffect } from "react"
import { useAuth } from "../context/AuthContext"
import { api } from "../api/client"
import { Button } from "../components/ui/button"
import { Badge } from "../components/ui/badge"
import { Card, CardHeader, CardTitle, CardDescription, CardContent } from "../components/ui/card"
import { Input } from "../components/ui/input"
import { Label } from "../components/ui/label"
import { Select } from "../components/ui/select"

export default function Rules() {
  const { token, workspace, wallet } = useAuth()
  const [rules, setRules] = useState([])
  const [loading, setLoading] = useState(true)
  const [showCreate, setShowCreate] = useState(false)
  const [form, setForm] = useState({
    name: "",
    trigger_type: "balance.low",
    condition: { op: "lt", left: "automation_balance", right: "5.0" },
    action: { type: "topup.from_income", percent: "4.0", targetBalance: "20.0" },
    cooldown_secs: 300,
  })

  const load = async () => {
    try {
      const r = await api.listRules(token, workspace?.id)
      setRules(Array.isArray(r.rules) ? r.rules : [])
    } catch (e) {
      console.error(e)
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => { load() }, [token])

  const handleCreate = async () => {
    if (!workspace || !wallet) {
      alert("No workspace or wallet — please log out and log in again")
      return
    }
    try {
      await api.createRule(token, {
        ...form,
        workspace_id: workspace.id,
        wallet_id: wallet.id,
      })
      setShowCreate(false)
      setForm({
        name: "",
        trigger_type: "balance.low",
        condition: { op: "lt", left: "automation_balance", right: "5.0" },
        action: { type: "topup.from_income", percent: "4.0", targetBalance: "20.0" },
        cooldown_secs: 300,
      })
      load()
    } catch (e) {
      alert(e.message)
    }
  }

  const handlePause = async (id) => { await api.pauseRule(token, id); load() }
  const handleResume = async (id) => { await api.resumeRule(token, id); load() }
  const handleDelete = async (id) => {
    if (!confirm("Delete this rule?")) return
    await api.deleteRule(token, id); load()
  }

  const statusVariant = (s) =>
    s === "active" ? "success" : s === "paused" ? "warning" : "secondary"

  return (
    <div className="max-w-6xl mx-auto px-6 py-8 space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold">Automation Rules</h1>
          <p className="text-muted-foreground text-sm mt-1">
            Wallet: <span className="font-mono text-xs">{wallet?.public_key}</span>
          </p>
        </div>
        <Button onClick={() => setShowCreate(!showCreate)}>
          {showCreate ? "Cancel" : "+ New Rule"}
        </Button>
      </div>

      {showCreate && (
        <Card>
          <CardHeader>
            <CardTitle>Create Rule</CardTitle>
            <CardDescription>Define a trigger, condition, and action</CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <div className="space-y-2">
              <Label>Rule Name</Label>
              <Input
                placeholder="e.g. Protect automation balance"
                value={form.name}
                onChange={(e) => setForm({ ...form, name: e.target.value })}
              />
            </div>
            <div className="space-y-2">
              <Label>Trigger Type</Label>
              <Select
                value={form.trigger_type}
                onChange={(e) => setForm({ ...form, trigger_type: e.target.value })}
              >
                <option value="balance.low">Balance Low</option>
                <option value="payment.received">Payment Received</option>
                <option value="schedule">Schedule</option>
                <option value="contract.event">Contract Event</option>
              </Select>
            </div>
            <div className="space-y-2">
              <Label>Cooldown (seconds)</Label>
              <Input
                type="number"
                value={form.cooldown_secs}
                onChange={(e) => setForm({ ...form, cooldown_secs: parseInt(e.target.value) })}
              />
            </div>
            <Button onClick={handleCreate} disabled={!form.name}>
              Create Rule
            </Button>
          </CardContent>
        </Card>
      )}

      {loading ? (
        <div className="text-center py-12 text-muted-foreground">Loading rules...</div>
      ) : rules.length === 0 ? (
        <Card>
          <CardContent className="text-center py-12">
            <p className="text-muted-foreground">No rules yet. Create your first automation rule.</p>
            <Button className="mt-4" onClick={() => setShowCreate(true)}>Create Rule</Button>
          </CardContent>
        </Card>
      ) : (
        <div className="space-y-3">
          {rules.map((rule) => (
            <Card key={rule.id}>
              <CardContent className="pt-6">
                <div className="flex items-start justify-between">
                  <div className="space-y-1">
                    <div className="flex items-center gap-2">
                      <span className="font-medium">{rule.name}</span>
                      <Badge variant={statusVariant(rule.status)}>{rule.status}</Badge>
                    </div>
                    <p className="text-sm text-muted-foreground">
                      Trigger: <span className="font-mono text-xs bg-muted px-1 py-0.5 rounded">{rule.trigger_type}</span>
                    </p>
                    <p className="text-xs text-muted-foreground">ID: {rule.id}</p>
                  </div>
                  <div className="flex gap-2">
                    {rule.status === "active"
                      ? <Button variant="outline" size="sm" onClick={() => handlePause(rule.id)}>Pause</Button>
                      : <Button variant="outline" size="sm" onClick={() => handleResume(rule.id)}>Resume</Button>
                    }
                    <Button variant="destructive" size="sm" onClick={() => handleDelete(rule.id)}>Delete</Button>
                  </div>
                </div>
              </CardContent>
            </Card>
          ))}
        </div>
      )}
    </div>
  )
}
