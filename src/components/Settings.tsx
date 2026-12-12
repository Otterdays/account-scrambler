import { getAppVersion } from "../services/api";
import { useState, useEffect } from "react";

export default function Settings() {
  const [version, setVersion] = useState("");

  useEffect(() => {
    getAppVersion().then(setVersion).catch(() => setVersion("unknown"));
  }, []);

  return (
    <div className="settings-panel">
      <h2>Settings</h2>

      <div className="settings-section">
        <h3>General</h3>
        <div className="setting-row">
          <label>App Version</label>
          <span className="setting-value">{version || "loading..."}</span>
        </div>
      </div>

      <div className="settings-section">
        <h3>Security</h3>
        <div className="setting-row">
          <label>Encrypt credentials at rest</label>
          <span className="setting-value badge-on">Enabled</span>
        </div>
        <div className="setting-row">
          <label>Session isolation</label>
          <span className="setting-value badge-on">Per-account</span>
        </div>
      </div>

      <div className="settings-section">
        <h3>Supported Services</h3>
        <div className="service-badges">
          <span className="service-badge github">GitHub</span>
          <span className="service-badge google">Google</span>
        </div>
      </div>
    </div>
  );
}
