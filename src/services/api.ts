import { invoke } from "@tauri-apps/api/core";
import type { Account, AccountWithStatus, ServiceType } from "./types";

// Account management commands

export async function getAccounts(): Promise<AccountWithStatus[]> {
  return invoke("get_accounts");
}

export async function addAccount(
  service: ServiceType,
  email: string,
  label: string,
): Promise<Account> {
  return invoke("add_account", { service, email, label });
}

export async function removeAccount(id: number): Promise<void> {
  return invoke("remove_account", { id });
}

export async function setActiveAccount(id: number): Promise<void> {
  return invoke("set_active_account", { id });
}

export async function getActiveAccount(): Promise<Account | null> {
  return invoke("get_active_account");
}

// Browser session commands

export async function launchBrowser(accountId: number): Promise<void> {
  return invoke("launch_browser", { accountId });
}

export async function saveSession(accountId: number): Promise<void> {
  return invoke("save_session", { accountId });
}

export async function loadSession(accountId: number): Promise<void> {
  return invoke("load_session", { accountId });
}

export async function navigateTo(url: string): Promise<void> {
  return invoke("navigate_to", { url });
}

// Auth commands

export async function startGithubLogin(accountId: number): Promise<string> {
  return invoke("start_github_login", { accountId });
}

export async function startGoogleLogin(accountId: number): Promise<string> {
  return invoke("start_google_login", { accountId });
}

// Browser commands

export async function openInBrowser(url: string): Promise<void> {
  return invoke("open_in_browser", { url });
}

export async function getLoginUrl(service: string): Promise<string> {
  return invoke("get_login_url", { service });
}

// App commands

export async function getAppVersion(): Promise<string> {
  return invoke("get_app_version");
}
