export type Engine = "chromium" | "firefox";
export type State = "stopped" | "starting" | "running" | "stopping" | "unknown";
export type Theme = "dark" | "light" | "system" | "amoled" | "catppuccin" | "tokyo";
export type View = "table" | "grid";
export type Preferences = { theme: Theme; view: View };

export interface Profile {
  id: string;
  name: string;
  description: string;
  engine: Engine;
  state: State;
  archived: boolean;
  last_launch: number | null;
  last_error: string | null;
}

export type ProfileInput = Pick<Profile, "name" | "description" | "engine">;
export type EngineInfo = { engine: Engine; available: boolean; profile_data_isolation: boolean; managed_process: boolean };
export type Doctor = {
  version: string; platform: string; architecture: string; sqlite: boolean; wayland: boolean;
  x11: boolean; isolation: string; network: string; engines: EngineInfo[];
};
export type Filter = "current" | "running" | "archived";
export type Sort = "name" | "recent";

export const engineLabel: Record<Engine, string> = { chromium: "Chromium", firefox: "Firefox" };
export const stateLabel: Record<State, string> = {
  stopped: "Stopped", starting: "Starting", running: "Running", stopping: "Stopping", unknown: "Unknown",
};

export function selectProfiles(profiles: Profile[], filter: Filter, query: string, sort: Sort) {
  const needle = query.trim().toLocaleLowerCase();
  return profiles.filter((profile) => {
    const category = filter === "archived" ? profile.archived :
      !profile.archived && (filter !== "running" || profile.state === "running");
    return category && [profile.name, profile.description, profile.engine].some((item) =>
      item.toLocaleLowerCase().includes(needle));
  }).sort((a, b) => {
    const byName = a.name.localeCompare(b.name);
    return sort === "name" ? byName : (b.last_launch ?? 0) - (a.last_launch ?? 0) || byName;
  });
}
