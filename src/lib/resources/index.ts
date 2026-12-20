import { convertFileSrc, invoke, isTauri } from "@tauri-apps/api/core";

export async function ensureResources(): Promise<string[]> {
  if (!isTauri()) return [];
  return invoke<string[]>("ensure_resources");
}

export async function resolveDataPath(relativePath: string): Promise<string> {
  if (!isTauri()) return `./data/${relativePath}`;
  return invoke<string>("resolve_data_path", { path: relativePath });
}

export async function resolveDataUrl(relativePath: string): Promise<string> {
  if (!isTauri()) return `./data/${relativePath}`;
  const path = await resolveDataPath(relativePath);
  return convertFileSrc(path);
}

export async function resolveSkinPath(skinId: string): Promise<string> {
  if (!isTauri()) return `./skins/${skinId}`;
  return invoke<string>("resolve_skin_path", { skin: skinId });
}

export async function resolveSkinUrl(skinId: string): Promise<string> {
  if (!isTauri()) return `./skins/${skinId}/`;
  const path = await resolveSkinPath(skinId);
  return `${convertFileSrc(path).replace(/\/$/, "")}/`;
}

export async function readBundledResource(relativePath: string): Promise<Uint8Array> {
  const result = await invoke<number[]>("read_resource", { path: relativePath });
  return new Uint8Array(result);
}
