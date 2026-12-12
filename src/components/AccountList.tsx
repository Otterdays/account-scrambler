import { useState } from "react";
import type { AccountWithStatus, ServiceType } from "../services/types";
import {
  addAccount,
  removeAccount,
  setActiveAccount,
  openInBrowser,
  getLoginUrl,
  startGithubLogin,
  startGoogleLogin,
} from "../services/api";

interface AccountListProps {
  accounts: AccountWithStatus[];
  activeAccountId: number | null;
  onAccountsChanged: () => void;
}

export default function AccountList({
  accounts,
  activeAccountId,
  onAccountsChanged,
}: AccountListProps) {
  const [showAddForm, setShowAddForm] = useState(false);
  const [newService, setNewService] = useState<ServiceType>("github");
  const [newEmail, setNewEmail] = useState("");
  const [newLabel, setNewLabel] = useState("");
  const [loginModal, setLoginModal] = useState<LoginModalData | null>(null);

  const handleAdd = async () => {
    if (!newEmail.trim()) return;
    await addAccount(newService, newEmail.trim(), newLabel.trim() || newEmail.trim());
    setNewEmail("");
    setNewLabel("");
    setShowAddForm(false);
    onAccountsChanged();
  };

  const handleRemove = async (id: number) => {
    if (confirm("Remove this account and its session data?")) {
      await removeAccount(id);
      onAccountsChanged();
    }
  };

  const handleActivate = async (id: number) => {
    await setActiveAccount(id);
    onAccountsChanged();
  };

  const handleLogin = async (account: AccountWithStatus) => {
    try {
      if (account.service === "github") {
        // GitHub: try device flow first, fall back to direct login
        try {
          const resultJson = await startGithubLogin(account.id);
          const result = JSON.parse(resultJson);
          setLoginModal({
            service: "github",
            verificationUri: result.verification_uri,
            userCode: result.user_code,
            expiresIn: result.expires_in,
            accountId: account.id,
          });
          // Also open the verification page in the browser
          await openInBrowser(result.verification_uri);
        } catch {
          // Device flow failed (likely no client ID), fall back to direct login
          const url = await getLoginUrl("github");
          await openInBrowser(url);
        }
      } else if (account.service === "google") {
        // Google: open the login page in the system browser
        try {
          const authUrl = await startGoogleLogin(account.id);
          await openInBrowser(authUrl);
        } catch {
          // Fall back to direct login URL
          const url = await getLoginUrl("google");
          await openInBrowser(url);
        }
      }
    } catch (err) {
      console.error("Login failed:", err);
      // Last resort: open the direct login page
      const url = await getLoginUrl(account.service).catch(
        () =>
          account.service === "github"
            ? "https://github.com/login"
            : "https://accounts.google.com/AddSession"
      );
      await openInBrowser(url).catch(console.error);
    }
  };

  const githubAccounts = accounts.filter((a) => a.service === "github");
  const googleAccounts = accounts.filter((a) => a.service === "google");

  return (
    <div className="account-list">
      <div className="list-header">
        <h2>Accounts</h2>
        <button className="btn btn-primary" onClick={() => setShowAddForm(!showAddForm)}>
          {showAddForm ? "Cancel" : "+ Add"}
        </button>
      </div>

      {showAddForm && (
        <div className="add-form">
          <select
            value={newService}
            onChange={(e) => setNewService(e.target.value as ServiceType)}
          >
            <option value="github">GitHub</option>
            <option value="google">Google</option>
          </select>
          <input
            type="email"
            placeholder="Email address"
            value={newEmail}
            onChange={(e) => setNewEmail(e.target.value)}
          />
          <input
            type="text"
            placeholder="Label (optional)"
            value={newLabel}
            onChange={(e) => setNewLabel(e.target.value)}
          />
          <button className="btn btn-primary" onClick={handleAdd}>
            Add Account
          </button>
        </div>
      )}

      <div className="account-group">
        <h3>GitHub ({githubAccounts.length})</h3>
        {githubAccounts.length === 0 && (
          <p className="empty-msg">No GitHub accounts added yet</p>
        )}
        {githubAccounts.map((account) => (
          <AccountCard
            key={account.id}
            account={account}
            isActive={account.id === activeAccountId}
            onActivate={() => handleActivate(account.id)}
            onRemove={() => handleRemove(account.id)}
            onLogin={() => handleLogin(account)}
          />
        ))}
      </div>

      <div className="account-group">
        <h3>Google ({googleAccounts.length})</h3>
        {googleAccounts.length === 0 && (
          <p className="empty-msg">No Google accounts added yet</p>
        )}
        {googleAccounts.map((account) => (
          <AccountCard
            key={account.id}
            account={account}
            isActive={account.id === activeAccountId}
            onActivate={() => handleActivate(account.id)}
            onRemove={() => handleRemove(account.id)}
            onLogin={() => handleLogin(account)}
          />
        ))}
      </div>

      {loginModal && (
        <LoginModal
          data={loginModal}
          onClose={() => setLoginModal(null)}
          onOpenBrowser={() => openInBrowser(loginModal.verificationUri)}
        />
      )}
    </div>
  );
}

// --- Login Modal ---

interface LoginModalData {
  service: string;
  verificationUri: string;
  userCode: string;
  expiresIn: number;
  accountId: number;
}

interface LoginModalProps {
  data: LoginModalData;
  onClose: () => void;
  onOpenBrowser: () => void;
}

function LoginModal({ data, onClose, onOpenBrowser }: LoginModalProps) {
  const [copied, setCopied] = useState(false);

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(data.userCode);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      // Clipboard API may not be available in Tauri webview
      // Fall back to selecting the text
      const el = document.getElementById("user-code");
      if (el) {
        const range = document.createRange();
        range.selectNodeContents(el);
        const sel = window.getSelection();
        sel?.removeAllRanges();
        sel?.addRange(range);
      }
    }
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>GitHub Device Login</h3>
          <button className="btn btn-sm btn-danger" onClick={onClose}>
            ✕
          </button>
        </div>
        <div className="modal-body">
          <p className="modal-instruction">
            Open the link below and enter the code:
          </p>
          <div className="modal-url">
            <a href="#" onClick={(e) => { e.preventDefault(); onOpenBrowser(); }}>
              {data.verificationUri}
            </a>
          </div>
          <div className="modal-code-section">
            <label>Your code:</label>
            <div className="modal-code" id="user-code" onClick={handleCopy}>
              {data.userCode}
            </div>
            <button className="btn btn-sm" onClick={handleCopy}>
              {copied ? "Copied!" : "Copy Code"}
            </button>
          </div>
          <div className="modal-footer-info">
            <span>Expires in {Math.floor(data.expiresIn / 60)} minutes</span>
            <button className="btn btn-primary btn-sm" onClick={onOpenBrowser}>
              Open in Browser
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

// --- Account Card ---

interface AccountCardProps {
  account: AccountWithStatus;
  isActive: boolean;
  onActivate: () => void;
  onRemove: () => void;
  onLogin: () => void;
}

function AccountCard({ account, isActive, onActivate, onRemove, onLogin }: AccountCardProps) {
  const serviceIcon = account.service === "github" ? "🐙" : "🔵";

  return (
    <div className={`account-card ${isActive ? "active" : ""}`}>
      <div className="account-info">
        <span className="service-icon">{serviceIcon}</span>
        <div>
          <div className="account-label">{account.label}</div>
          <div className="account-email">{account.email}</div>
        </div>
      </div>
      <div className="account-actions">
        {account.session_valid && <span className="status-dot valid" title="Session valid" />}
        <button
          className="btn btn-sm btn-login"
          onClick={onLogin}
          title={`Login with ${account.service}`}
        >
          Login
        </button>
        {isActive && <span className="active-badge">Active</span>}
        {!isActive && (
          <button className="btn btn-sm" onClick={onActivate}>
            Switch
          </button>
        )}
        <button className="btn btn-sm btn-danger" onClick={onRemove}>
          ✕
        </button>
      </div>
    </div>
  );
}
