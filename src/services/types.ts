// Types matching the Rust backend models

export interface Account {
  id: number;
  service: ServiceType;
  email: string;
  label: string;
  is_active: boolean;
  created_at: string;
}

export type ServiceType = "github" | "google";

export interface AccountWithStatus extends Account {
  session_valid: boolean;
  last_used: string | null;
}
