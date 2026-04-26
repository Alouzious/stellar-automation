import { useState, useEffect } from "react"
import { useAuth } from "../context/AuthContext"
import { api } from "../api/client"
import { Badge } from "../components/ui/badge"
import { Card, CardContent } from "../components/ui/card"

export default function Executions() {
  const { token } = useAuth()
  const [executions, setExecutions] = useState([])
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    const load = async () => {
      try {
        const r = await api.listExecutions(token)
        setExecutions(Array.isArray(r.executions) ? r.executions : [])
      } catch (e) {
        console.error(e)
      } finally {
        setLoading(false)
      }
    }
    load()
  }, [token])

  const statusVariant = (s) => {
    if (s === "success") return "success"
    if (s === "failed") return "destructive"
    if (s === "pending" || s === "simulating") return "warning"
    return "secondary"
  }

  return (
    <div className="max-w-6xl mx-auto px-6 py-8 space-y-6">
      <div>
        <h1 className="text-2xl font-bold">Execution History</h1>
        <p className="text-muted-foreground text-sm mt-1">Every rule execution with its outcome and tx hash</p>
      </div>

      {loading ? (
        <div className="text-center py-12 text-muted-foreground">Loading executions...</div>
      ) : executions.length === 0 ? (
        <Card>
          <CardContent className="text-center py-12">
            <p className="text-muted-foreground">No executions yet. Rules will appear here once they fire.</p>
          </CardContent>
        </Card>
      ) : (
        <div className="space-y-3">
          {executions.map((exec) => (
            <Card key={exec.id}>
              <CardContent className="pt-6">
                <div className="flex items-start justify-between">
                  <div className="space-y-1">
                    <div className="flex items-center gap-2">
                      <Badge variant={statusVariant(exec.status)}>{exec.status}</Badge>
                      <span className="text-xs font-mono text-muted-foreground">{exec.id}</span>
                    </div>
                    {exec.tx_hash && (
                      <p className="text-xs text-muted-foreground">
                        TX: <span className="font-mono">{exec.tx_hash}</span>
                      </p>
                    )}
                    {exec.error_message && (
                      <p className="text-xs text-destructive">{exec.error_message}</p>
                    )}
                  </div>
                  <span className="text-xs text-muted-foreground">
                    {new Date(exec.started_at).toLocaleString()}
                  </span>
                </div>
              </CardContent>
            </Card>
          ))}
        </div>
      )}
    </div>
  )
}
