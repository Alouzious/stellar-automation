import { NavLink } from "react-router-dom"
import { useAuth } from "../../context/AuthContext"
import { cn } from "../../lib/utils"

const links = [
  { to: "/", label: "Dashboard", icon: "⬡" },
  { to: "/rules", label: "Rules", icon: "⚡" },
  { to: "/executions", label: "Executions", icon: "📋" },
]

export default function Sidebar() {
  const { user, logout } = useAuth()

  return (
    <aside className="w-64 min-h-screen border-r bg-card flex flex-col">
      {/* Logo */}
      <div className="px-6 py-5 border-b">
        <div className="flex items-center gap-2">
          <div className="w-8 h-8 bg-primary rounded-lg flex items-center justify-center">
            <span className="text-primary-foreground font-bold text-sm">S</span>
          </div>
          <div>
            <p className="font-semibold text-sm">Stellar Automation</p>
            <p className="text-xs text-muted-foreground">Testnet</p>
          </div>
        </div>
      </div>

      {/* Nav */}
      <nav className="flex-1 px-3 py-4 space-y-1">
        {links.map(({ to, label, icon }) => (
          <NavLink
            key={to}
            to={to}
            end={to === "/"}
            className={({ isActive }) =>
              cn(
                "flex items-center gap-3 px-3 py-2 rounded-md text-sm font-medium transition-colors",
                isActive
                  ? "bg-primary text-primary-foreground"
                  : "text-muted-foreground hover:bg-accent hover:text-accent-foreground"
              )
            }
          >
            <span>{icon}</span>
            {label}
          </NavLink>
        ))}
      </nav>

      {/* User */}
      <div className="px-3 py-4 border-t">
        <div className="px-3 py-2">
          <p className="text-xs text-muted-foreground truncate">{user?.stellar_address}</p>
        </div>
        <button
          onClick={logout}
          className="w-full text-left px-3 py-2 text-sm text-muted-foreground hover:text-destructive hover:bg-accent rounded-md transition-colors"
        >
          Disconnect
        </button>
      </div>
    </aside>
  )
}
