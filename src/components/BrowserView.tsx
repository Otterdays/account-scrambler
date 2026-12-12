import { useState } from "react";
import { navigateTo } from "../services/api";

interface BrowserViewProps {
  accountId: number | null;
  accountLabel: string | null;
}

export default function BrowserView({ accountId, accountLabel }: BrowserViewProps) {
  const [url, setUrl] = useState("https://github.com");

  const handleNavigate = () => {
    if (accountId !== null) {
      navigateTo(url);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter") handleNavigate();
  };

  if (accountId === null) {
    return (
      <div className="browser-placeholder">
        <div className="placeholder-content">
          <span className="placeholder-icon">🔀</span>
          <h3>No Active Account</h3>
          <p>Select or add an account to start browsing</p>
        </div>
      </div>
    );
  }

  return (
    <div className="browser-view">
      <div className="browser-toolbar">
        <div className="browser-account-badge">
          {accountLabel || "Account"}
        </div>
        <div className="browser-url-bar">
          <input
            type="text"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder="Enter URL..."
          />
          <button className="btn btn-sm" onClick={handleNavigate}>
            Go
          </button>
        </div>
      </div>
      <div className="browser-content">
        <div className="browser-notice">
          <p>Embedded browser loads the active account's session.</p>
          <p>Session data is isolated per account.</p>
        </div>
      </div>
    </div>
  );
}
