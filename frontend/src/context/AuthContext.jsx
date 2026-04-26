import { createContext, useContext, useState } from "react"

const AuthContext = createContext(null)

export function AuthProvider({ children }) {
  const [token, setToken] = useState(() => localStorage.getItem("sa_token"))
  const [user, setUser] = useState(() => {
    const u = localStorage.getItem("sa_user")
    return u ? JSON.parse(u) : null
  })
  const [workspace, setWorkspace] = useState(() => {
    const w = localStorage.getItem("sa_workspace")
    return w ? JSON.parse(w) : null
  })
  const [wallet, setWallet] = useState(() => {
    const w = localStorage.getItem("sa_wallet")
    return w ? JSON.parse(w) : null
  })

  const login = (token, user, workspace, wallet) => {
    localStorage.setItem("sa_token", token)
    localStorage.setItem("sa_user", JSON.stringify(user))
    localStorage.setItem("sa_workspace", JSON.stringify(workspace))
    localStorage.setItem("sa_wallet", JSON.stringify(wallet))
    setToken(token)
    setUser(user)
    setWorkspace(workspace)
    setWallet(wallet)
  }

  const logout = () => {
    localStorage.removeItem("sa_token")
    localStorage.removeItem("sa_user")
    localStorage.removeItem("sa_workspace")
    localStorage.removeItem("sa_wallet")
    setToken(null)
    setUser(null)
    setWorkspace(null)
    setWallet(null)
  }

  return (
    <AuthContext.Provider value={{
      token, user, workspace, wallet,
      login, logout,
      isAuthenticated: !!token
    }}>
      {children}
    </AuthContext.Provider>
  )
}

export function useAuth() {
  const ctx = useContext(AuthContext)
  if (!ctx) throw new Error("useAuth must be used inside AuthProvider")
  return ctx
}
