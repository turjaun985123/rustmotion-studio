// UI string tables (English + Bangla) for the main panels.
// Project content (dialogue, titles) is never translated — only
// editor chrome. Language choice persists in localStorage.

export type Lang = "en" | "bn";

export const STRINGS = {
  en: {
    open: "Open",
    new: "New",
    save: "Save",
    saveAs: "Save as",
    undo: "Undo",
    redo: "Redo",
    validate: "Validate",
    previewFrame: "Preview frame",
    recent: "Recent",
    palette: "Commands",
    palettePlaceholder: "Type a command…",
    scenes: "Scenes",
    hierarchy: "Scene hierarchy",
    objects: "Objects",
    characters: "Characters",
    layers: "Layers",
    camera: "Camera",
    look: "Look / render",
    lights: "Lights",
    subtitleStyle: "Subtitle style",
    projectSettings: "Project settings",
    assets: "Asset browser",
    importAsset: "Import (copies into project)",
    relink: "Relink",
    searchAssets: "Search assets…",
    allKinds: "All kinds",
    demoAssetNote: "Demo: derived from project references, files not checked.",
    timeline: "Timeline",
    split: "Split",
    duplicate: "Duplicate",
    delete: "Delete",
    snap: "Snap",
    zoom: "Zoom",
    play: "Play",
    pause: "Pause",
    keyframes: "Keyframes",
    activity: "Session activity",
    markers: "Markers & regions",
    addMarker: "Add marker",
    addRegion: "Add region",
    loopRegion: "Loop region",
    property: "Property",
    easing: "Easing",
    loopMode: "Loop",
    saved: "Saved",
    unsaved: "Unsaved changes",
    autosaved: "Autosaved",
    recovery: "An autosave from a previous session was found.",
    restore: "Restore autosave",
    discard: "Discard",
    guides: "Safe guides",
    profile: "Profile",
    stale: "Stale — project edited since this frame rendered",
    shortcuts: "Keyboard shortcuts",
    inspector: "Inspector",
    exportMp4: "Export MP4",
    language: "বাংলা",
  },
  bn: {
    open: "খুলুন",
    new: "নতুন",
    save: "সংরক্ষণ",
    saveAs: "অন্য নামে সংরক্ষণ",
    undo: "পূর্বাবস্থা",
    redo: "আবার করুন",
    validate: "যাচাই",
    previewFrame: "ফ্রেম প্রিভিউ",
    recent: "সাম্প্রতিক",
    palette: "কমান্ড",
    palettePlaceholder: "কমান্ড লিখুন…",
    scenes: "দৃশ্য",
    hierarchy: "দৃশ্যের তালিকা",
    objects: "বস্তু",
    characters: "চরিত্র",
    layers: "লেয়ার",
    camera: "ক্যামেরা",
    look: "লুক / রেন্ডার",
    lights: "আলো",
    subtitleStyle: "সাবটাইটেল স্টাইল",
    projectSettings: "প্রকল্প সেটিংস",
    assets: "অ্যাসেট ব্রাউজার",
    importAsset: "আমদানি (প্রকল্পে কপি হয়)",
    relink: "আবার যুক্ত করুন",
    searchAssets: "অ্যাসেট খুঁজুন…",
    allKinds: "সব ধরন",
    demoAssetNote: "ডেমো: প্রকল্পের রেফারেন্স থেকে নেওয়া, ফাইল যাচাই হয়নি।",
    timeline: "টাইমলাইন",
    split: "ভাগ করুন",
    duplicate: "নকল করুন",
    delete: "মুছুন",
    snap: "স্ন্যাপ",
    zoom: "জুম",
    play: "চালান",
    pause: "থামান",
    keyframes: "কীফ্রেম",
    activity: "সেশনের কার্যকলাপ",
    markers: "মার্কার ও অঞ্চল",
    addMarker: "মার্কার যোগ",
    addRegion: "অঞ্চল যোগ",
    loopRegion: "অঞ্চল লুপ",
    property: "বৈশিষ্ট্য",
    easing: "ইজিং",
    loopMode: "লুপ",
    saved: "সংরক্ষিত",
    unsaved: "অসংরক্ষিত পরিবর্তন",
    autosaved: "অটোসেভ হয়েছে",
    recovery: "আগের সেশনের একটি অটোসেভ পাওয়া গেছে।",
    restore: "অটোসেভ ফিরিয়ে আনুন",
    discard: "বাতিল করুন",
    guides: "সেফ গাইড",
    profile: "প্রোফাইল",
    stale: "পুরনো — এই ফ্রেমের পর প্রকল্প বদলেছে",
    shortcuts: "কীবোর্ড শর্টকাট",
    inspector: "ইন্সপেক্টর",
    exportMp4: "MP4 রপ্তানি",
    language: "English",
  },
} as const;

export type StringKey = keyof (typeof STRINGS)["en"];
export type Translate = (key: StringKey) => string;

export function translator(lang: Lang): Translate {
  return (key) => STRINGS[lang][key] ?? STRINGS.en[key] ?? key;
}

const STORAGE_KEY = "rustmotion-lang";

export function loadLang(): Lang {
  try {
    return localStorage.getItem(STORAGE_KEY) === "bn" ? "bn" : "en";
  } catch {
    return "en";
  }
}

export function saveLang(lang: Lang): void {
  try {
    localStorage.setItem(STORAGE_KEY, lang);
  } catch {
    // Private mode / no storage: language just won't persist.
  }
}
