import { useState, useEffect, useCallback } from "react";
import AccountList from "./components/AccountList";
import BrowserView from "./components/BrowserView";
import Settings from "./components/Settings";
import { getAccounts, getActiveAccount } from "./services/api";
import type { AccountWithStatus, Account } from "./services/types";
import "./App.css";

type Tab = "accounts" | "browser" | "settings";

function App() {
  const [accounts, setAccounts] = useState<AccountWithStatus[]>([]);
  const [activeAccount, setActiveAccount] = useState<Account | null>(null);
  const [activeTab, setActiveTab] = useState<Tab>("accounts");
  const [loading, setLoading] = useState(true);

  const refreshData = useCallback(async () => {
    try {
      const [accts, active] = await Promise.all([getAccounts(), getActiveAccount()]);
      setAccounts(accts);
      setActiveAccount(active);
    } catch (err) {
      console.error("Failed to load data:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refreshData();
  }, [refreshData]);

  const activeAccountId = activeAccount?.id ?? null;
  const activeAccountLabel = activeAccount?.label ?? null;

  if (loading) {
    return (
      <div className="app-loading">
        <div className="spinner" />
        <p>Loading Account Scrambler...</p>
      </div>
    );
  }

  return (
    <div className="app">
      <header className="app-header">
        <h1>Account Scrambler</h1>
        <nav className="app-nav">
          <button
            className={activeTab === "accounts" ? "active" : ""}
            onClick={() => setActiveTab("accounts")}
          >
            Accounts
          </button>
          <button
            className={activeTab === "browser" ? "active" : ""}
            onClick={() => setActiveTab("browser")}
          >
            Browser
          </button>
          <button
            className={activeTab === "settings" ? "active" : ""}
            onClick={() => setActiveTab("settings")}
          >
            Settings
          </button>
        </nav>
      </header>

      <main className="app-main">
        {activeTab === "accounts" && (
          <AccountList
            accounts={accounts}
            activeAccountId={activeAccountId}
            onAccountsChanged={refreshData}
          />
        )}
        {activeTab === "browser" && (
          <BrowserView
            accountId={activeAccountId}
            accountLabel={activeAccountLabel}
          />
        )}
        {activeTab === "settings" && <Settings />}
      </main>
    </div>
  );
}

export default App;
