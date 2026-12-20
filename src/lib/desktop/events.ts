export const PET_EVENTS = {
  config: "pet:config:update",
  state: "pet:state:update",
  toast: "pet:toast",
  event: "pet:event",
  motion: "pet:motion",
  look: "pet:look",
  navigate: "pet:navigate",
  bubble: "pet:bubble",
  bubbleStreamStart: "pet:bubble:stream:start",
  bubbleChunk: "pet:bubble:stream:chunk",
  bubbleStreamEnd: "pet:bubble:stream:end",
  musicNow: "pet:music:now",
  musicList: "pet:music:list",
  catalogChanged: "pet:catalog:changed",
  flavor: "pet:flavor",
  skins: "pet:skins",
  photos: "pet:photos",
  files: "pet:files",
} as const;

export interface PetEvent {
  id: string;
  type: string;
  until: number;
  label?: string;
  icon?: string;
}

export interface BubblePayload {
  text: string;
  duration: number;
}

export interface MusicNowPayload {
  title: string;
  line: string;
  playing: boolean;
}
