const BASE_URL = import.meta.env.VITE_API_URL || "http://localhost:3001"

async function request(method, path, body = null, token = null) {
  const headers = { "Content-Type": "application/json" }
  if (token) headers["Authorization"] = `Bearer ${token}`

  const res = await fetch(`${BASE_URL}${path}`, {
    method,
    headers,
    body: body ? JSON.stringify(body) : null,
  })

  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: "Unknown error" }))
    throw new Error(err.error || `HTTP ${res.status}`)
  }

  return res.json()
}

export const api = {
  challenge: (stellar_address) =>
    request("POST", "/v1/auth/challenge", { stellar_address }),
  verify: (stellar_address, signature, challenge) =>
    request("POST", "/v1/auth/verify", { stellar_address, signature, challenge }),
  me: (token) =>
    request("GET", "/v1/me", null, token),

  createWallet: (token, data) =>
    request("POST", "/v1/wallets", data, token),
  listWallets: (token) =>
    request("GET", "/v1/wallets", null, token),
  getWallet: (token, id) =>
    request("GET", `/v1/wallets/${id}`, null, token),
  getBalance: (token, id) =>
    request("GET", `/v1/wallets/${id}/balance`, null, token),

  createRule: (token, data) =>
    request("POST", "/v1/rules", data, token),
  listRules: (token, workspace_id) =>
    request("GET", `/v1/rules?workspace_id=${workspace_id}`, null, token),
  getRule: (token, id) =>
    request("GET", `/v1/rules/${id}`, null, token),
  pauseRule: (token, id) =>
    request("POST", `/v1/rules/${id}/pause`, null, token),
  resumeRule: (token, id) =>
    request("POST", `/v1/rules/${id}/resume`, null, token),
  deleteRule: (token, id) =>
    request("DELETE", `/v1/rules/${id}`, null, token),
  testRule: (token, id) =>
    request("POST", `/v1/rules/${id}/test`, null, token),

  listExecutions: (token, workspace_id) =>
    request("GET", `/v1/executions?workspace_id=${workspace_id || ''}`, null, token),
  getExecution: (token, id) =>
    request("GET", `/v1/executions/${id}`, null, token),

  health: () =>
    request("GET", "/health"),
}
