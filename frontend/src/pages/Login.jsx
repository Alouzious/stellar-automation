import { useState } from "react"
import { useAuth } from "../context/AuthContext"
import { api } from "../api/client"
import { Button } from "../components/ui/button"
import { Card, CardHeader, CardTitle, CardDescription, CardContent } from "../components/ui/card"
import { Input } from "../components/ui/input"
import { Label } from "../components/ui/label"

export default function Login() {
  const { login } = useAuth()
  const [address, setAddress] = useState("")
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState(null)

  const handleLogin = async () => {
    if (!address.trim()) return
    setLoading(true)
    setError(null)
    try {
      const { challenge } = await api.challenge(address)
      const result = await api.verify(address, "placeholder_sig", challenge)
      login(result.token, result.user, result.workspace, result.wallet)
    } catch (e) {
      setError(e.message)
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="min-h-screen flex items-center justify-center bg-background">
      <Card className="w-full max-w-md">
        <CardHeader className="text-center">
          <div className="mx-auto mb-4 w-12 h-12 bg-primary rounded-full flex items-center justify-center">
            <span className="text-primary-foreground text-xl font-bold">S</span>
          </div>
          <CardTitle>Stellar Automation</CardTitle>
          <CardDescription>
            Connect your Stellar wallet to manage automation rules
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          {error && (
            <div className="rounded-md bg-destructive/10 text-destructive px-4 py-3 text-sm">
              {error}
            </div>
          )}
          <div className="space-y-2">
            <Label htmlFor="address">Stellar Wallet Address</Label>
            <Input
              id="address"
              placeholder="G..."
              value={address}
              onChange={(e) => setAddress(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && handleLogin()}
            />
          </div>
          <Button
            className="w-full"
            onClick={handleLogin}
            disabled={loading || !address.trim()}
          >
            {loading ? "Connecting..." : "Connect Wallet"}
          </Button>
          <p className="text-xs text-center text-muted-foreground">
            Freighter wallet signing coming soon. Enter any Stellar address to explore.
          </p>
        </CardContent>
      </Card>
    </div>
  )
}
