import type { Doctor, EngineInfo, Preferences, Profile, ProfileInput } from "./model";

type Requests = {
  list: [object, Profile[]];
  engines: [object, EngineInfo[]];
  doctor: [object, Doctor];
  preferences: [object, Preferences];
  save_preferences: [{ preferences: Preferences }, Preferences];
  create: [{ input: ProfileInput }, Profile];
  update: [{ id: string; input: ProfileInput }, Profile];
  start: [{ id: string }, Profile];
  stop: [{ id: string }, Profile];
  clone: [{ id: string }, Profile];
  archive: [{ id: string; archived: boolean }, Profile];
};

type WindowWithBridge = Window & {
  webkit?: { messageHandlers?: { voidNative?: { postMessage(message: string): Promise<string> } } };
};

export async function call<K extends keyof Requests>(op: K, payload: Requests[K][0]): Promise<Requests[K][1]> {
  const bridge = (window as WindowWithBridge).webkit?.messageHandlers?.voidNative;
  if (!bridge) throw new Error("Open VOID in its desktop window to connect to local profiles.");
  const reply = JSON.parse(await bridge.postMessage(JSON.stringify({ op, ...payload }))) as
    { data: Requests[K][1] } | { error: string };
  if ("error" in reply) throw new Error(reply.error);
  return reply.data;
}

export function errorMessage(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}
