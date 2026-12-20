import { invoke } from "@tauri-apps/api/core";
import { relaunch } from "@tauri-apps/plugin-process";
import { openUrl } from "@tauri-apps/plugin-opener";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { register } from "@tauri-apps/plugin-global-shortcut";
import { emit, listen } from "@tauri-apps/api/event";
import { logWarn } from "../log";
import type { PetApi } from "../../api";
import { DEFAULT_CONFIG, createSave, ITEMS, JOBS, type PetConfig, type PetSave } from "../../shared/petState";
import { DEFAULT_LLM, type LlmConfig } from "../../shared/llm";
import { PET_EVENTS, type BubblePayload, type MusicNowPayload } from "./events";

type DesktopPetApi = Partial<PetApi>;

function reportFailure(operation: string, error: unknown): void {
  void logWarn(`${operation} failed: ${String(error)}`);
}

function subscribe<T>(name: string, callback: (payload: T) => void): () => void {
  let disposed = false;
  let unsubscribe: (() => void) | undefined;
  void listen<T>(name, (event) => callback(event.payload))
    .then((off) => {
      if (disposed) off();
      else unsubscribe = off;
    })
    .catch((error: unknown) => reportFailure(`Subscribe to ${name}`, error));
  return () => {
    disposed = true;
    unsubscribe?.();
  };
}

async function openView(view: string, tab?: string, arg?: string): Promise<void> {
  try {
    await invoke("open_view_command", { view, tab: tab ?? null, arg: arg ?? null });
  } catch (error) {
    reportFailure(`Open ${view} window`, error);
  }
}

export async function installDesktopApi(): Promise<void> {
  const existing = window.pet as DesktopPetApi | undefined;
  let desktopConfig: PetConfig = { ...DEFAULT_CONFIG };
  let desktopSave: PetSave = createSave();
  try {
    const savedConfig = localStorage.getItem("vattir-desktop-config");
    if (savedConfig) desktopConfig = { ...DEFAULT_CONFIG, ...JSON.parse(savedConfig) };
  } catch (error) {
    void logWarn(`Could not read desktop config: ${String(error)}`);
  }
  try {
    const savedSave = localStorage.getItem("vattir-desktop-save");
    if (savedSave) desktopSave = JSON.parse(savedSave) as PetSave;
  } catch (error) {
    void logWarn(`Could not read desktop save: ${String(error)}`);
  }
  let desktopLlm: LlmConfig = { ...DEFAULT_LLM };
  const hotkeyCandidates = [
    "Control+Alt+H",
    "Control+Alt+Shift+H",
    "Control+Alt+Shift+S",
    "Control+Alt+F10",
  ];
  let hotkey = "";
  for (const candidate of hotkeyCandidates) {
    try {
      await register(candidate, () => {
        void invoke("toggle_view", { label: "main" }).catch((error: unknown) => {
          reportFailure("Toggle pet window from shortcut", error);
        });
      });
      hotkey = candidate;
      break;
    } catch (error) {
      void logWarn(`Desktop shortcut registration failed: ${candidate}: ${String(error)}`);
    }
  }
  const desktop: DesktopPetApi = {
    platform: "tauri",
    dragStart: () => {
      void invoke("start_dragging").catch((error: unknown) => reportFailure("Start window drag", error));
    },
    dragEnd: () => undefined,
    quit: () => {
      void invoke("quit_app").catch((error: unknown) => reportFailure("Quit application", error));
    },
    openPanel: () => {
      void openView("panel");
    },
    openPanelAt: (tab: string, arg?: string) => {
      void openView("panel", tab, arg);
    },
    closePanel: () => {
      void invoke("close_view", { label: "panel" }).catch((error: unknown) => reportFailure("Close panel window", error));
    },
    toggleMenu: () => {
      void invoke("toggle_view", { label: "menu" }).catch((error: unknown) => reportFailure("Toggle menu", error));
    },
    showMenu: () => {
      void openView("menu");
    },
    hideMenu: () => {
      void invoke("hide_view", { label: "menu" }).catch((error: unknown) => reportFailure("Hide menu", error));
    },
    openStorage: () => {
      void openView("storage");
    },
    openDetail: () => {
      void openView("detail");
    },
    openEditor: () => {
      void openView("editor");
    },
    openMusic: () => {
      void openView("music");
    },
    openLyric: () => {
      void openView("lyric");
    },
    closeLyric: () => {
      void invoke("close_view", { label: "lyric" }).catch((error: unknown) => reportFailure("Close lyric window", error));
    },
    closeBubble: () => {
      void invoke("close_view", { label: "bubble" }).catch((error: unknown) => reportFailure("Close bubble window", error));
    },
    setChatExpanded: (open: boolean) => {
      void (open ? openView("chat") : invoke("hide_view", { label: "chat" }))
        .catch((error: unknown) => reportFailure("Update chat window", error));
    },
    selectMenu: (tab: string) => {
      void emit(PET_EVENTS.navigate, { tab }).catch((error: unknown) => reportFailure("Navigate from menu", error));
    },
    sendLook: (payload: { x: number; y: number; inside?: boolean }) => {
      void emit(PET_EVENTS.look, payload).catch((error: unknown) => reportFailure("Publish pet gaze position", error));
    },
    bark: (kind: string) => {
      void invoke("bark", { kind }).catch((error: unknown) => reportFailure("Play pet reaction", error));
    },
    eventResolve: (id: string) => {
      void invoke("event_resolve", { id }).catch((error: unknown) => reportFailure("Resolve pet event", error));
    },
    chat: async (text: string) => {
      try {
        return await invoke<{ ok: boolean; reply: string }>("chat", { text });
      } catch (error) {
        reportFailure("Send chat message", error);
        return { ok: false, reply: "聊天服务暂不可用，请查看日志。" };
      }
    },
    openUpdate: (url: string) => {
      void openUrl(url).catch((error: unknown) => reportFailure("Open update URL", error));
    },
    openDataDir: () => {
      void invoke("open_data_dir").catch((error: unknown) => reportFailure("Open data directory", error));
    },
    getHotkey: async () => hotkey,
    getConfig: async () => {
      try {
        const stored = await invoke<Partial<PetConfig>>("get_config");
        desktopConfig = { ...DEFAULT_CONFIG, ...stored };
        await invoke("set_view_ignore_cursor", { label: "main", ignore: desktopConfig.clickThrough });
      } catch (error) {
        reportFailure("Read or apply Tauri config", error);
      }
      return desktopConfig;
    },
    setConfig: async (patch: Partial<PetConfig>) => {
      try {
        desktopConfig = await invoke<PetConfig>("set_config", { patch });
        desktopConfig = { ...DEFAULT_CONFIG, ...desktopConfig };
        await emit(PET_EVENTS.config, desktopConfig);
        await invoke("set_view_ignore_cursor", { label: "main", ignore: desktopConfig.clickThrough });
      } catch (error) {
        reportFailure("Persist desktop config", error);
      }
      try {
        localStorage.setItem("vattir-desktop-config", JSON.stringify(desktopConfig));
      } catch (error) {
        reportFailure("Cache desktop config", error);
      }
      return desktopConfig;
    },
    getState: async () => {
      try {
        const stored = await invoke<PetSave | null>("get_state");
        if (stored) desktopSave = stored;
        else desktopSave = await invoke<PetSave>("save_state", { state: desktopSave });
      } catch (error) {
        reportFailure("Read or initialize Tauri state", error);
      }
      return desktopSave;
    },
    saveCalibration: (id: string, calibration: unknown) => {
      void invoke("save_calibration", { id, calibration })
        .catch((error: unknown) => reportFailure("Save skin calibration", error));
    },
    action: async (name: string, payload?: unknown) => {
      try {
        return await invoke<Awaited<ReturnType<PetApi["action"]>>>("action", { name, payload: payload ?? null });
      } catch (error) {
        reportFailure(`Pet action ${name}`, error);
        return { ok: false, message: "操作失败，请查看日志。" };
      }
    },
    getCatalog: async () => {
      try {
        const catalog = await invoke<{ items?: unknown[]; jobs?: unknown[] }>("get_catalog");
        return {
          items: catalog.items ?? ITEMS,
          jobs: catalog.jobs ?? JOBS,
        };
      } catch (error) {
        void logWarn(`Could not read Tauri catalog: ${String(error)}`);
        return { items: ITEMS, jobs: JOBS };
      }
    },
    saveCatalog: async (data: unknown) => {
      try {
        const result = await invoke<{ ok: boolean; message: string }>("save_catalog", { data });
        await emit("pet:catalog:changed");
        return result;
      } catch (error) {
        void logWarn(`Could not save Tauri catalog: ${String(error)}`);
        return { ok: false, message: "目录保存失败" };
      }
    },
    getMods: async () => invoke<string[]>("get_mods"),
    addMod: async () => {
      try {
        const selected = await openDialog({
          multiple: false,
          directory: false,
          filters: [{ name: "JSON MOD", extensions: ["json"] }],
        });
        if (!selected) return { ok: false, message: "已取消", mods: await invoke<string[]>("get_mods") };
        return await invoke<{ ok: boolean; message: string; mods: string[] }>("add_mod", { source: selected });
      } catch (error) {
        void logWarn(`Could not add Tauri MOD: ${String(error)}`);
        return { ok: false, message: "MOD 添加失败", mods: await invoke<string[]>("get_mods") };
      }
    },
    removeMod: async (name: string) => invoke<string[]>("remove_mod", { name }),
    repairSkins: async () => invoke("repair_skins"),
    dataInfo: async () => invoke("data_info"),
    getFlavor: async () => desktopConfig.flavorMode === "normal" ? "normal" : "chemistry",
    getSkins: async () => invoke<Array<{ id: string; name: string; active: boolean }>>("get_skins"),
    getProfiles: async () => invoke<Array<{ id: string; name: string; active: boolean; level: string }>>("get_profiles"),
    getPhotos: async () => invoke("get_photos"),
    getFiles: async () => invoke("get_files"),
    getKb: async () => [],
    getWs: async () => [],
    getLlm: async () => {
      try {
        const stored = await invoke<Partial<LlmConfig>>("get_llm");
        desktopLlm = { ...DEFAULT_LLM, ...stored };
      } catch (error) {
        void logWarn(`Could not read Tauri LLM config: ${String(error)}`);
      }
      return desktopLlm;
    },
    setLlm: async (patch: Partial<LlmConfig>) => {
      try {
        desktopLlm = await invoke<LlmConfig>("set_llm", { patch });
      } catch (error) {
        desktopLlm = { ...desktopLlm, ...patch };
        void logWarn(`Could not persist Tauri LLM config: ${String(error)}`);
      }
      return desktopLlm;
    },
    getChatPresets: async () => ({ presets: [], nextAt: 0 }),
    getBubble: async () => {
      try {
        return await invoke("get_bubble");
      } catch (error) {
        reportFailure("Read current bubble", error);
        throw error;
      }
    },
    getDailySpecial: async () => ({
      itemId: "",
      price: 0,
      day: "",
      name: "",
      origin: 0,
      claimed: true,
    }),
    getMusicBase: async () => "",
    getMusicPlaylist: async () => [],
    listMusic: async () => ({ dir: "", tracks: [] }),
    chooseMusicDir: async () => ({ dir: "", tracks: [] }),
    onConfig: (callback) => subscribe<PetConfig>(PET_EVENTS.config, callback),
    onState: (callback) => subscribe<PetSave>(PET_EVENTS.state, callback),
    onCatalogChanged: (callback) => subscribe<void>(PET_EVENTS.catalogChanged, callback),
    onFlavor: (callback) => subscribe<"chemistry" | "normal">(PET_EVENTS.flavor, callback),
    onSkins: (callback) => subscribe(PET_EVENTS.skins, callback),
    onPhotos: (callback) => subscribe(PET_EVENTS.photos, callback),
    onFiles: (callback) => subscribe(PET_EVENTS.files, callback),
    onToast: (callback) => subscribe<string>(PET_EVENTS.toast, callback),
    onEvent: (callback) => subscribe(PET_EVENTS.event, callback),
    onMotion: (callback) => subscribe<string>(PET_EVENTS.motion, callback),
    onLook: (callback) => subscribe(PET_EVENTS.look, callback),
    onNavigate: (callback) => subscribe(PET_EVENTS.navigate, callback),
    onBubble: (callback) => subscribe<BubblePayload>(PET_EVENTS.bubble, callback),
    onBubbleStreamStart: (callback) => subscribe<void>("pet:bubble:stream:start", callback),
    onBubbleChunk: (callback) => subscribe<string>("pet:bubble:stream:chunk", callback),
    onBubbleStreamEnd: (callback) => subscribe<{ duration: number }>("pet:bubble:stream:end", callback),
    sendMusicNow: (payload: MusicNowPayload) => {
      void invoke("publish_music_now", { payload }).catch((error: unknown) => reportFailure("Publish music state", error));
    },
    onMusicNow: (callback) => {
      const off = subscribe<MusicNowPayload>(PET_EVENTS.musicNow, callback);
      void invoke<MusicNowPayload | null>("get_music_now").then((payload) => {
        if (payload) callback(payload);
      }).catch((error: unknown) => reportFailure("Read current music state", error));
      return off;
    },
    onMusicList: (callback) => subscribe(PET_EVENTS.musicList, callback),
    relaunchApp: () => {
      void relaunch().catch((error: unknown) => reportFailure("Relaunch application", error));
    },
  };

  const merged = Object.assign({}, existing, desktop) as Record<string, unknown>;
  const proxy = new Proxy(merged, {
    get(target, property) {
      if (typeof property === "string" && property in target) {
        return target[property];
      }
      if (typeof property !== "string") return undefined;
      return (..._args: unknown[]) => {
        const error = new Error(`Desktop API ${property} has not been migrated.`);
        reportFailure(`Call unmigrated desktop API ${property}`, error);
        throw error;
      };
    },
  });

  window.pet = proxy as unknown as PetApi;
}
