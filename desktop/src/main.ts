import { invoke as tauriInvoke } from "@tauri-apps/api/core";

document.addEventListener("contextmenu", (e) => e.preventDefault());

const IN_TAURI = "__TAURI_INTERNALS__" in window;

function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!IN_TAURI) return Promise.reject(new Error("Not running inside Tauri"));
  return tauriInvoke<T>(cmd, args);
}

import { applyStaticI18n, getUiLocale, setUiLocale, syncUiLocaleSelect, t } from "./i18n";

type WorldRow = { name: string; category: string; canCreate: boolean };
type DataCenterGroup = { name: string; worlds: WorldRow[] };
type ListPayload = { lodestone_url: string; dataCenters: DataCenterGroup[] };

const LOCALE_TO_URL = {
  jp: "https://jp.finalfantasyxiv.com/lodestone/worldstatus/",
  na: "https://na.finalfantasyxiv.com/lodestone/worldstatus/",
  eu: "https://eu.finalfantasyxiv.com/lodestone/worldstatus/",
  de: "https://de.finalfantasyxiv.com/lodestone/worldstatus/",
  fr: "https://fr.finalfantasyxiv.com/lodestone/worldstatus/",
} as const;

type CanonicalLocale = keyof typeof LOCALE_TO_URL;
type LocaleChoice = CanonicalLocale | "custom";

const INTERVAL_SEC_MIN = 1;
const INTERVAL_SEC_MAX = 86400;
const DEFAULT_INTERVAL_SEC = 5;

const elUiLocale = document.getElementById("ui-locale") as HTMLSelectElement;
const elLocale = document.getElementById("lodestone-locale") as HTMLSelectElement;
const elCustom = document.getElementById("lodestone-custom-url") as HTMLInputElement;
const elCustomWrap = document.getElementById("lodestone-custom-wrap") as HTMLDivElement;
const elIntervalMin = document.getElementById("interval-ui-min") as HTMLInputElement;
const elIntervalSec = document.getElementById("interval-ui-sec") as HTMLInputElement;
const elNotifyOpenMin = document.getElementById("notify-open-ui-min") as HTMLInputElement;
const elNotifyOpenSec = document.getElementById("notify-open-ui-sec") as HTMLInputElement;
const elStatus = document.getElementById("status-msg") as HTMLParagraphElement;
const elErrorWrap = document.getElementById("status-error-wrap") as HTMLDivElement;
const elErrorBody = document.getElementById("status-error-body") as HTMLPreElement;
const elList = document.getElementById("world-list") as HTMLDivElement;
const elWorldsSummary = document.getElementById("worlds-summary") as HTMLParagraphElement;
const elCloseToTray = document.getElementById("close-to-tray") as HTMLInputElement;
const elNotifyPersistent = document.getElementById("notify-persistent") as HTMLInputElement;
const elNotifyResetDay = document.getElementById("notify-reset-day") as HTMLInputElement;
const elResetDaysBefore = document.getElementById("reset-days-before") as HTMLInputElement;
const elResetHoursBefore = document.getElementById("reset-hours-before") as HTMLInputElement;
const elNotifyMaintenance = document.getElementById("notify-maintenance") as HTMLInputElement;
const elDcCongRegion = document.getElementById("dc-congestion-region") as HTMLSelectElement;
const elDcCongChecks = document.getElementById("dc-congestion-checks") as HTMLDivElement;
const elDcCongAll = document.getElementById("dc-congestion-all") as HTMLButtonElement;
const elDcCongClear = document.getElementById("dc-congestion-clear") as HTMLButtonElement;
const elNotifyDcCongestMin = document.getElementById(
  "notify-dc-congest-ui-min",
) as HTMLInputElement;
const elNotifyDcCongestSec = document.getElementById(
  "notify-dc-congest-ui-sec",
) as HTMLInputElement;
const elSettingsModal = document.getElementById("settings-modal") as HTMLDivElement;
const elBtnSettings = document.getElementById("btn-settings") as HTMLButtonElement;
const elBtnModalClose = document.getElementById("settings-modal-close") as HTMLButtonElement;

const elNotificationVolume = document.getElementById("notification-volume") as HTMLInputElement;
const elNotificationVolumeValue = document.getElementById(
  "notification-volume-value",
) as HTMLSpanElement;

const SOUND_KINDS = ["status_change", "dc_congestion", "reset", "maintenance"] as const;
type SoundKind = (typeof SOUND_KINDS)[number];
type SoundChoice = "default" | "none" | string;
const BUILTIN_SOUNDS = new Set(["se10", "se13", "se15", "duty_ready"]);

const notificationSounds: Record<SoundKind, SoundChoice> = {
  status_change: "default",
  dc_congestion: "default",
  reset: "default",
  maintenance: "default",
};

let notificationVolume = 100;

function syncVolumeDisplay(): void {
  elNotificationVolumeValue.textContent = `${notificationVolume}%`;
}

elNotificationVolume.addEventListener("input", () => {
  notificationVolume = parseInt(elNotificationVolume.value, 10) || 100;
  syncVolumeDisplay();
  void invoke("set_notification_volume", { value: notificationVolume }).catch(() => {});
});

function initSoundRows(): void {
  for (const kind of SOUND_KINDS) {
    const row = document.querySelector<HTMLDivElement>(`.sound-row[data-sound-kind="${kind}"]`);
    if (!row) continue;
    const select = row.querySelector<HTMLSelectElement>(".sound-select");
    const browseBtn = row.querySelector<HTMLButtonElement>(".sound-browse");
    const pathLabel = row.querySelector<HTMLSpanElement>(".sound-path-label");
    if (!select || !browseBtn || !pathLabel) continue;

    const syncVisibility = (): void => {
      const isCustom = select.value === "custom";
      browseBtn.classList.toggle("is-hidden", !isCustom);
      const val = notificationSounds[kind];
      const hasCustomPath = val !== "default" && val !== "none" && !BUILTIN_SOUNDS.has(val);
      pathLabel.classList.toggle("is-hidden", !isCustom || !hasCustomPath);
      if (hasCustomPath) {
        const name = val.replace(/\\/g, "/").split("/").pop() ?? val;
        pathLabel.textContent = name;
        pathLabel.title = val;
      }
    };

    select.addEventListener("change", () => {
      if (
        select.value === "default" ||
        select.value === "none" ||
        BUILTIN_SOUNDS.has(select.value)
      ) {
        notificationSounds[kind] = select.value;
        syncVisibility();
      } else if (select.value === "custom") {
        void pickSoundForKind(kind, select, syncVisibility);
      }
    });

    browseBtn.addEventListener("click", () => {
      void pickSoundForKind(kind, select, syncVisibility);
    });

    syncVisibility();
  }
}

async function pickSoundForKind(
  kind: SoundKind,
  select: HTMLSelectElement,
  syncVisibility: () => void,
): Promise<void> {
  try {
    const path = await invoke<string | null>("pick_sound_file");
    if (path) {
      notificationSounds[kind] = path;
      select.value = "custom";
    } else {
      if (notificationSounds[kind] === "default" || notificationSounds[kind] === "none") {
        select.value = notificationSounds[kind] as string;
      }
    }
  } catch {
    /* not inside Tauri */
  }
  syncVisibility();
}

function applySoundsFromConfig(cfg: {
  notification_sounds?: Record<string, string>;
  notification_volume?: number;
}): void {
  const vol = typeof cfg.notification_volume === "number" ? cfg.notification_volume : 100;
  notificationVolume = Math.max(0, Math.min(100, Math.round(vol)));
  elNotificationVolume.value = String(notificationVolume);
  syncVolumeDisplay();
  const raw = cfg.notification_sounds ?? {};
  for (const kind of SOUND_KINDS) {
    const val = raw[kind];
    if (val === "none") {
      notificationSounds[kind] = "none";
    } else if (!val || val === "default") {
      notificationSounds[kind] = "default";
    } else {
      notificationSounds[kind] = val;
    }

    const row = document.querySelector<HTMLDivElement>(`.sound-row[data-sound-kind="${kind}"]`);
    if (!row) continue;
    const select = row.querySelector<HTMLSelectElement>(".sound-select");
    const browseBtn = row.querySelector<HTMLButtonElement>(".sound-browse");
    const pathLabel = row.querySelector<HTMLSpanElement>(".sound-path-label");
    if (!select || !browseBtn || !pathLabel) continue;

    const sv = notificationSounds[kind];
    if (sv === "default" || sv === "none" || BUILTIN_SOUNDS.has(sv)) {
      select.value = sv;
    } else {
      select.value = "custom";
    }

    const isCustom = select.value === "custom";
    browseBtn.classList.toggle("is-hidden", !isCustom);
    const hasCustomPath = !BUILTIN_SOUNDS.has(sv) && sv !== "default" && sv !== "none";
    pathLabel.classList.toggle("is-hidden", !isCustom || !hasCustomPath);
    if (hasCustomPath) {
      const name = sv.replace(/\\/g, "/").split("/").pop() ?? sv;
      pathLabel.textContent = name;
      pathLabel.title = sv;
    }
  }
}

function buildNotificationSoundsForSave(): Record<string, string> {
  const out: Record<string, string> = {};
  for (const kind of SOUND_KINDS) {
    out[kind] = notificationSounds[kind];
  }
  return out;
}

const STATUS_DETAIL_THRESHOLD = 240;

const DC_TAB_STORAGE_KEY = "ff14-world-watch-active-dc";

const DC_REGION_MAP: Record<string, string> = {
  Elemental: "Japan",
  Gaia: "Japan",
  Mana: "Japan",
  Meteor: "Japan",
  Aether: "North America",
  Crystal: "North America",
  Dynamis: "North America",
  Primal: "North America",
  Chaos: "Europe",
  Light: "Europe",
  Shadow: "Europe",
  Materia: "Oceania",
};

const REGION_I18N: Record<string, Record<string, string>> = {
  Japan: { ja: "日本", en: "Japan" },
  "North America": { ja: "北米", en: "North America" },
  Europe: { ja: "欧州", en: "Europe" },
  Oceania: { ja: "オセアニア", en: "Oceania" },
};

function regionForDc(dcName: string): string {
  return DC_REGION_MAP[dcName] ?? "";
}

function regionLabel(region: string): string {
  const locale = getUiLocale();
  return REGION_I18N[region]?.[locale] ?? region;
}

const REGIONS_ORDERED = ["Japan", "Oceania", "Europe", "North America"] as const;

const REGION_DCS: Record<string, string[]> = {};
for (const [dc, region] of Object.entries(DC_REGION_MAP)) {
  if (!REGION_DCS[region]) REGION_DCS[region] = [];
  REGION_DCS[region].push(dc);
}

const dcCongestionSelected = new Set<string>();

function initDcCongestionUI(): void {
  elDcCongRegion.replaceChildren();
  for (const region of REGIONS_ORDERED) {
    const opt = document.createElement("option");
    opt.value = region;
    opt.textContent = regionLabel(region);
    elDcCongRegion.appendChild(opt);
  }
  elDcCongRegion.addEventListener("change", () => renderDcCongestionChecks());
  elDcCongAll.addEventListener("click", () => {
    const region = elDcCongRegion.value;
    for (const dc of REGION_DCS[region] ?? []) dcCongestionSelected.add(dc);
    renderDcCongestionChecks();
  });
  elDcCongClear.addEventListener("click", () => {
    const region = elDcCongRegion.value;
    for (const dc of REGION_DCS[region] ?? []) dcCongestionSelected.delete(dc);
    renderDcCongestionChecks();
  });
  renderDcCongestionChecks();
}

function renderDcCongestionChecks(): void {
  const region = elDcCongRegion.value;
  const dcs = REGION_DCS[region] ?? [];
  elDcCongChecks.replaceChildren();
  for (const dc of dcs) {
    const label = document.createElement("label");
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = dcCongestionSelected.has(dc);
    cb.addEventListener("change", () => {
      if (cb.checked) dcCongestionSelected.add(dc);
      else dcCongestionSelected.delete(dc);
    });
    label.appendChild(cb);
    label.appendChild(document.createTextNode(` ${dc}`));
    elDcCongChecks.appendChild(label);
  }
}

function setDcCongestionFromConfig(dcs: string[]): void {
  dcCongestionSelected.clear();
  for (const dc of dcs) {
    if (dc in DC_REGION_MAP) dcCongestionSelected.add(dc);
  }
  renderDcCongestionChecks();
}

function getDcCongestionDcs(): string[] {
  return [...dcCongestionSelected].sort();
}

let lastWorldPayload: ListPayload | null = null;

function readPreferredDcTabName(): string | null {
  try {
    const s = localStorage.getItem(DC_TAB_STORAGE_KEY);
    return s?.trim() ? s.trim() : null;
  } catch {
    return null;
  }
}

function writePreferredDcTabName(name: string): void {
  try {
    localStorage.setItem(DC_TAB_STORAGE_KEY, name);
  } catch {
    /* private mode */
  }
}

function looksLikeNetworkTraceback(msg: string): boolean {
  const s = msg.toLowerCase();
  return (
    s.includes("urllib3") ||
    s.includes("getaddrinfo") ||
    s.includes("connection refused") ||
    s.includes("connection aborted") ||
    s.includes("connection reset") ||
    s.includes("timed out") ||
    s.includes("timeout") ||
    s.includes("name or service not known") ||
    s.includes("failed to establish") ||
    s.includes("newconnectionerror")
  );
}

function setStatus(msg: string, isError = false): void {
  elStatus.classList.toggle("error", isError);
  if (!isError) {
    elErrorWrap.classList.add("is-hidden");
    elErrorBody.textContent = "";
    elStatus.textContent = msg;
    return;
  }

  const multiline = msg.includes("\n");
  const long = msg.length > STATUS_DETAIL_THRESHOLD;
  if (multiline || long) {
    const netHint = looksLikeNetworkTraceback(msg) ? t("statusNetworkHint") : "";
    elStatus.textContent = `${t("statusFetchFailedSummary")}${netHint}`;
    elErrorBody.textContent = msg;
    elErrorWrap.classList.remove("is-hidden");
  } else {
    elErrorWrap.classList.add("is-hidden");
    elErrorBody.textContent = "";
    elStatus.textContent = msg;
  }
}

function normalizeCanonicalLocale(s: string): CanonicalLocale | null {
  const t0 = s.trim().toLowerCase();
  if (t0 === "ja") return "jp";
  if (t0 in LOCALE_TO_URL) return t0 as CanonicalLocale;
  return null;
}

function inferLocaleFromUrl(urlStr: string): LocaleChoice {
  const t0 = urlStr.trim();
  if (!t0) return "jp";
  let u: URL;
  try {
    u = new URL(t0.endsWith("/") ? t0 : `${t0}/`);
  } catch {
    return "custom";
  }
  for (const [loc, base] of Object.entries(LOCALE_TO_URL)) {
    try {
      if (new URL(base).host === u.host) return loc as CanonicalLocale;
    } catch {
      /* skip */
    }
  }
  return "custom";
}

function syncCustomVisibility(): void {
  const isCustom = elLocale.value === "custom";
  elCustomWrap.classList.toggle("is-hidden", !isCustom);
}

function applyLodestoneFromConfig(cfg: {
  lodestone_url?: string;
  lodestone_locale?: unknown;
}): void {
  const urlRaw = typeof cfg.lodestone_url === "string" ? cfg.lodestone_url.trim() : "";

  if (urlRaw) {
    const inf = inferLocaleFromUrl(urlRaw);
    elLocale.value = inf;
    elCustom.value = inf === "custom" ? urlRaw : "";
  } else {
    const locStr =
      typeof cfg.lodestone_locale === "string" ? cfg.lodestone_locale.trim().toLowerCase() : "";
    if (locStr === "custom") {
      elLocale.value = "custom";
      elCustom.value = "";
    } else {
      const c = normalizeCanonicalLocale(locStr);
      elLocale.value = c ?? "jp";
      elCustom.value = "";
    }
  }
  syncCustomVisibility();
}

function getResolvedLodestoneUrl(): string | null {
  if (elLocale.value === "custom") {
    const u = elCustom.value.trim();
    if (!u) return null;
    return u.endsWith("/") ? u : `${u}/`;
  }
  const key = elLocale.value as CanonicalLocale;
  return LOCALE_TO_URL[key] ?? LOCALE_TO_URL.jp;
}

function lodestoneLocaleForSave(): LocaleChoice {
  return elLocale.value as LocaleChoice;
}

function clampIntervalSec(n: number): number {
  if (!Number.isFinite(n)) return DEFAULT_INTERVAL_SEC;
  return Math.min(INTERVAL_SEC_MAX, Math.max(INTERVAL_SEC_MIN, Math.round(n)));
}

function splitIntervalSec(total: number): { min: number; sec: number } {
  const t = clampIntervalSec(total);
  return { min: Math.floor(t / 60), sec: t % 60 };
}

function intervalSecFromConfig(cfg: { interval_sec?: unknown; interval_min?: unknown }): number {
  if (cfg.interval_sec !== undefined && cfg.interval_sec !== null) {
    const n =
      typeof cfg.interval_sec === "number"
        ? cfg.interval_sec
        : parseInt(String(cfg.interval_sec), 10);
    return clampIntervalSec(n);
  }
  if (cfg.interval_min !== undefined && cfg.interval_min !== null) {
    const m =
      typeof cfg.interval_min === "number"
        ? cfg.interval_min
        : parseInt(String(cfg.interval_min), 10);
    if (!Number.isFinite(m)) return DEFAULT_INTERVAL_SEC;
    return clampIntervalSec(m * 60);
  }
  return DEFAULT_INTERVAL_SEC;
}

function intervalSecFromNotifyOpenConfig(
  cfg: { notify_open_interval_sec?: unknown },
  _pollSec: number,
): number {
  if (cfg.notify_open_interval_sec === undefined || cfg.notify_open_interval_sec === null) {
    return 30;
  }
  const n =
    typeof cfg.notify_open_interval_sec === "number"
      ? cfg.notify_open_interval_sec
      : parseInt(String(cfg.notify_open_interval_sec), 10);
  return clampIntervalSec(n);
}

function intervalSecFromDcCongestRepeatConfig(cfg: {
  notify_dc_congestion_repeat_interval_sec?: unknown;
}): number {
  const raw = cfg.notify_dc_congestion_repeat_interval_sec;
  if (raw === undefined || raw === null) return 300;
  const n = typeof raw === "number" ? raw : parseInt(String(raw), 10);
  if (!Number.isFinite(n) || n <= 0) return 0;
  return clampIntervalSec(n);
}

function formatIntervalLabel(sec: number): string {
  const total = clampIntervalSec(sec);
  if (total < 60) return `${total}${t("secShort")}`;
  const m = Math.floor(total / 60);
  const s = total % 60;
  if (s === 0) return t("minOnly", { m });
  return t("minSec", { m, s });
}

function normalizeIntervalInputs(): void {
  const total = readIntervalSecondsForSave();
  const { min, sec } = splitIntervalSec(total);
  elIntervalMin.value = String(min);
  elIntervalSec.value = String(sec);
}

function readIntervalSecondsForSave(): number {
  const m = parseInt(elIntervalMin.value, 10);
  const s = parseInt(elIntervalSec.value, 10);
  const minPart = Number.isFinite(m) ? m : 0;
  const secPart = Number.isFinite(s) ? s : 0;
  return clampIntervalSec(minPart * 60 + secPart);
}

function normalizeNotifyOpenInputs(): void {
  const total = readNotifyOpenSecondsForSave();
  const { min, sec } = splitIntervalSec(total);
  elNotifyOpenMin.value = String(min);
  elNotifyOpenSec.value = String(sec);
}

function readNotifyOpenSecondsForSave(): number {
  const m = parseInt(elNotifyOpenMin.value, 10);
  const s = parseInt(elNotifyOpenSec.value, 10);
  const minPart = Number.isFinite(m) ? m : 0;
  const secPart = Number.isFinite(s) ? s : 0;
  return clampIntervalSec(minPart * 60 + secPart);
}

function normalizeDcCongestRepeatInputs(): void {
  const total = readDcCongestRepeatSecondsForSave();
  const { min, sec } = splitIntervalSec(total);
  elNotifyDcCongestMin.value = String(min);
  elNotifyDcCongestSec.value = String(sec);
}

function readDcCongestRepeatSecondsForSave(): number {
  const m = parseInt(elNotifyDcCongestMin.value, 10);
  const s = parseInt(elNotifyDcCongestSec.value, 10);
  const minPart = Number.isFinite(m) ? m : 0;
  const secPart = Number.isFinite(s) ? s : 0;
  const t = minPart * 60 + secPart;
  if (t <= 0) return 0;
  return clampIntervalSec(t);
}

async function loadSavedConfig(): Promise<void> {
  try {
    const raw = await invoke<string>("read_watch_config");
    const cfg = JSON.parse(raw || "{}") as {
      lodestone_url?: string;
      lodestone_locale?: unknown;
      interval_sec?: unknown;
      interval_min?: unknown;
      notify_open_interval_sec?: unknown;
      close_to_tray?: unknown;
      notify_dc_congestion?: unknown;
      notify_dc_congestion_dcs?: unknown;
      notify_dc_congestion_repeat_interval_sec?: unknown;
      notification_persistent?: unknown;
      notify_reset_day?: unknown;
      notify_reset_days_before?: unknown;
      notify_reset_hours_before?: unknown;
      notify_maintenance?: unknown;
      notification_sounds?: Record<string, string>;
      notification_volume?: number;
    };
    applySoundsFromConfig(cfg);
    applyLodestoneFromConfig(cfg);
    elCloseToTray.checked = cfg.close_to_tray !== false;
    elNotifyPersistent.checked = cfg.notification_persistent !== false;
    elNotifyResetDay.checked = cfg.notify_reset_day !== false;
    const rd = typeof cfg.notify_reset_days_before === "number" ? cfg.notify_reset_days_before : 3;
    elResetDaysBefore.value = String(Math.max(0, Math.min(6, Math.round(rd))));
    const rh =
      typeof cfg.notify_reset_hours_before === "number" ? cfg.notify_reset_hours_before : 12;
    elResetHoursBefore.value = String(Math.max(0, Math.min(24, Math.round(rh))));
    elNotifyMaintenance.checked = cfg.notify_maintenance !== false;
    const hasDcsKey = Object.hasOwn(cfg, "notify_dc_congestion_dcs");
    if (cfg.notify_dc_congestion === false) {
      setDcCongestionFromConfig([]);
    } else if (
      Array.isArray(cfg.notify_dc_congestion_dcs) &&
      cfg.notify_dc_congestion_dcs.length > 0
    ) {
      const names = (cfg.notify_dc_congestion_dcs as unknown[]).filter(
        (x): x is string => typeof x === "string",
      );
      setDcCongestionFromConfig(names);
    } else if (
      cfg.notify_dc_congestion === true ||
      (hasDcsKey &&
        Array.isArray(cfg.notify_dc_congestion_dcs) &&
        cfg.notify_dc_congestion_dcs.length === 0)
    ) {
      setDcCongestionFromConfig(Object.keys(DC_REGION_MAP));
    } else {
      setDcCongestionFromConfig([]);
    }
    try {
      await invoke("set_close_to_tray", { value: elCloseToTray.checked });
    } catch {
      /* plain browser */
    }
    const pollTotal = intervalSecFromConfig(cfg);
    const { min, sec } = splitIntervalSec(pollTotal);
    elIntervalMin.value = String(min);
    elIntervalSec.value = String(sec);
    const notifyTotal = intervalSecFromNotifyOpenConfig(cfg, pollTotal);
    const ns = splitIntervalSec(notifyTotal);
    elNotifyOpenMin.value = String(ns.min);
    elNotifyOpenSec.value = String(ns.sec);
    const dcRep = intervalSecFromDcCongestRepeatConfig(cfg);
    const dr = splitIntervalSec(dcRep);
    elNotifyDcCongestMin.value = String(dr.min);
    elNotifyDcCongestSec.value = String(dr.sec);
  } catch {
    applySoundsFromConfig({});
    applyLodestoneFromConfig({});
    const { min, sec } = splitIntervalSec(DEFAULT_INTERVAL_SEC);
    elIntervalMin.value = String(min);
    elIntervalSec.value = String(sec);
    const nos = splitIntervalSec(30);
    elNotifyOpenMin.value = String(nos.min);
    elNotifyOpenSec.value = String(nos.sec);
    const dcr = splitIntervalSec(300);
    elNotifyDcCongestMin.value = String(dcr.min);
    elNotifyDcCongestSec.value = String(dcr.sec);
    elCloseToTray.checked = true;
    elNotifyPersistent.checked = true;
    elNotifyResetDay.checked = true;
    elResetDaysBefore.value = "3";
    elResetHoursBefore.value = "12";
    elNotifyMaintenance.checked = true;
    setDcCongestionFromConfig([]);
    try {
      await invoke("set_close_to_tray", { value: true });
    } catch {
      /* plain browser */
    }
  }
}

function renderWorlds(data: ListPayload, selected: Set<string>): void {
  lastWorldPayload = data;

  elList.replaceChildren();
  const root = document.createElement("div");
  root.className = "dc-tabs";

  const tabList = document.createElement("div");
  tabList.className = "dc-tab-list";
  tabList.setAttribute("role", "tablist");
  tabList.setAttribute("aria-label", t("worldsDcTabsAria"));

  const panelsWrap = document.createElement("div");
  panelsWrap.className = "dc-panels";

  const regionOrder: Record<string, number> = {};
  REGIONS_ORDERED.forEach((r, i) => {
    regionOrder[r] = i;
  });
  const sortedDcs = [...data.dataCenters].sort((a, b) => {
    const ra = regionOrder[regionForDc(a.name)] ?? 99;
    const rb = regionOrder[regionForDc(b.name)] ?? 99;
    return ra - rb;
  });

  const preferred = readPreferredDcTabName();
  let activeIdx = preferred ? sortedDcs.findIndex((dc) => dc.name === preferred) : 0;
  if (activeIdx < 0) activeIdx = 0;

  const tabs: HTMLButtonElement[] = [];
  const panels: HTMLElement[] = [];

  const activate = (idx: number): void => {
    const i = Math.max(0, Math.min(idx, tabs.length - 1));
    tabs.forEach((btn, j) => {
      const on = j === i;
      btn.setAttribute("aria-selected", on ? "true" : "false");
      btn.tabIndex = on ? 0 : -1;
    });
    panels.forEach((p, j) => {
      const on = j === i;
      p.classList.toggle("is-active", on);
      p.setAttribute("aria-hidden", on ? "false" : "true");
    });
    const dc = sortedDcs[i];
    if (dc) writePreferredDcTabName(dc.name);
  };

  let prevRegion = "";
  let currentRow: HTMLDivElement | null = null;
  sortedDcs.forEach((dc, idx) => {
    const region = regionForDc(dc.name);
    if (region && region !== prevRegion) {
      currentRow = document.createElement("div");
      currentRow.className = "dc-tab-row";
      const sep = document.createElement("span");
      sep.className = "dc-tab-region";
      sep.textContent = regionLabel(region);
      sep.setAttribute("aria-hidden", "true");
      currentRow.append(sep);
      tabList.append(currentRow);
      prevRegion = region;
    }

    const panelId = `dc-panel-${idx}`;
    const tabId = `dc-tab-${idx}`;

    const tab = document.createElement("button");
    tab.type = "button";
    tab.className = "dc-tab";
    tab.id = tabId;
    tab.setAttribute("role", "tab");
    tab.setAttribute("aria-controls", panelId);
    tab.setAttribute("aria-selected", "false");
    tab.textContent = dc.name;
    tab.addEventListener("click", () => activate(idx));
    tab.addEventListener("keydown", (ev) => {
      if (ev.key === "ArrowRight" || ev.key === "ArrowDown") {
        ev.preventDefault();
        const next = idx + 1 >= tabs.length ? 0 : idx + 1;
        activate(next);
        tabs[next]?.focus();
      } else if (ev.key === "ArrowLeft" || ev.key === "ArrowUp") {
        ev.preventDefault();
        const prev = idx - 1 < 0 ? tabs.length - 1 : idx - 1;
        activate(prev);
        tabs[prev]?.focus();
      } else if (ev.key === "Home") {
        ev.preventDefault();
        activate(0);
        tabs[0]?.focus();
      } else if (ev.key === "End") {
        ev.preventDefault();
        const last = tabs.length - 1;
        activate(last);
        tabs[last]?.focus();
      }
    });
    tabs.push(tab);
    (currentRow ?? tabList).append(tab);

    const panel = document.createElement("div");
    panel.className = "dc-panel";
    panel.id = panelId;
    panel.setAttribute("role", "tabpanel");
    panel.setAttribute("aria-labelledby", tabId);
    panel.setAttribute("aria-hidden", "true");

    const col = document.createElement("div");
    col.className = "dc-column dc-column--solo";
    const head = document.createElement("div");
    head.className = "dc-header";
    head.textContent = dc.name;
    const stack = document.createElement("div");
    stack.className = "dc-worlds";

    for (const w of dc.worlds) {
      const row = document.createElement("label");
      row.className = `world-item world-item--${w.canCreate ? "open" : "blocked"}`;
      const cb = document.createElement("input");
      cb.type = "checkbox";
      cb.checked = selected.has(w.name);
      cb.dataset.world = w.name;
      const body = document.createElement("span");
      body.className = "world-item-body";
      const nameEl = document.createElement("span");
      nameEl.className = "world-name";
      nameEl.textContent = w.name;
      const meta = document.createElement("span");
      meta.className = "world-meta";
      const stateLabel = w.canCreate ? t("worldOpen") : t("worldBlocked");
      meta.textContent = `${w.category} · ${stateLabel}`;
      body.append(nameEl, meta);
      row.append(cb, body);
      stack.append(row);
    }

    col.append(head, stack);
    panel.append(col);
    panels.push(panel);
    panelsWrap.append(panel);
  });

  root.append(tabList, panelsWrap);
  elList.append(root);

  if (tabs.length > 0) {
    activate(activeIdx);
    tabs[activeIdx].tabIndex = 0;
  }
}

function getSelectedWorlds(): string[] {
  const out: string[] = [];
  elList.querySelectorAll<HTMLInputElement>(".dc-worlds input[type=checkbox]").forEach((cb) => {
    if (cb.checked && cb.dataset.world) {
      out.push(cb.dataset.world);
    }
  });
  return out;
}

async function fetchWorlds(): Promise<void> {
  const url = getResolvedLodestoneUrl();
  if (!url) {
    setStatus(t("statusCustomMissing"), true);
    return;
  }
  setStatus(t("fetching"));
  try {
    const json = await invoke<string>("list_worlds", { url });
    const data = JSON.parse(json) as ListPayload;
    let saved = new Set<string>();
    try {
      const raw = await invoke<string>("read_watch_config");
      const cfg = JSON.parse(raw || "{}") as { worlds?: string[] };
      if (Array.isArray(cfg.worlds)) {
        saved = new Set(cfg.worlds.filter((x) => typeof x === "string" && x.trim()));
      }
    } catch {
      /* ignore */
    }
    renderWorlds(data, saved);
    const nWorlds = data.dataCenters.reduce((acc, dc) => acc + dc.worlds.length, 0);
    elWorldsSummary.textContent = t("worldsSummary", { nWorlds, nDc: data.dataCenters.length });
    setStatus("");
  } catch (e) {
    setStatus(e instanceof Error ? e.message : String(e), true);
    elList.replaceChildren();
    lastWorldPayload = null;
  }
}

async function saveNotificationConfig(): Promise<void> {
  const url = getResolvedLodestoneUrl();
  if (!url) {
    setStatus(t("statusCustomMissingSave"), true);
    return;
  }
  const worlds = getSelectedWorlds();
  const intervalSec = readIntervalSecondsForSave();
  const notifyOpenSec = readNotifyOpenSecondsForSave();
  const dcCongestRepeatSec = readDcCongestRepeatSecondsForSave();
  const dcCongestionDcs = getDcCongestionDcs();
  normalizeIntervalInputs();
  normalizeNotifyOpenInputs();
  normalizeDcCongestRepeatInputs();
  try {
    let cfg: Record<string, unknown> = {};
    try {
      const raw = await invoke<string>("read_watch_config");
      cfg = JSON.parse(raw || "{}") as Record<string, unknown>;
    } catch {
      /* first launch — start from empty */
    }
    cfg.lodestone_locale = lodestoneLocaleForSave();
    cfg.lodestone_url = url;
    cfg.worlds = worlds;
    cfg.interval_sec = intervalSec;
    cfg.notify_open_interval_sec = notifyOpenSec;
    cfg.notification_locale = getUiLocale();
    cfg.notify_dc_congestion = dcCongestionDcs.length > 0;
    cfg.notify_dc_congestion_dcs = dcCongestionDcs;
    cfg.notify_reset_day = elNotifyResetDay.checked;
    cfg.notify_reset_days_before = Math.max(
      0,
      Math.min(6, parseInt(elResetDaysBefore.value, 10) || 0),
    );
    cfg.notify_reset_hours_before = Math.max(
      0,
      Math.min(24, parseInt(elResetHoursBefore.value, 10) || 0),
    );
    cfg.notify_maintenance = elNotifyMaintenance.checked;
    cfg.notification_sounds = buildNotificationSoundsForSave();
    cfg.notification_volume = notificationVolume;
    if (dcCongestRepeatSec > 0) {
      cfg.notify_dc_congestion_repeat_interval_sec = dcCongestRepeatSec;
    } else {
      delete cfg.notify_dc_congestion_repeat_interval_sec;
    }
    await invoke("save_watch_config", { json: JSON.stringify(cfg, null, 2) });
    try {
      await invoke("restart_crawler");
    } catch {
      /* tray/daemon may be unavailable in plain browser */
    }
    const pollLabel = formatIntervalLabel(intervalSec);
    const openLabel = formatIntervalLabel(notifyOpenSec);
    const dcRepeatLabel =
      dcCongestRepeatSec > 0 ? formatIntervalLabel(dcCongestRepeatSec) : t("notifyDcCongestOff");
    setStatus(
      worlds.length
        ? t("statusSavedFiltered", {
            count: worlds.length,
            poll: pollLabel,
            open: openLabel,
            dcRepeat: dcRepeatLabel,
          })
        : t("statusSavedAll", { poll: pollLabel, open: openLabel, dcRepeat: dcRepeatLabel }),
    );
  } catch (e) {
    setStatus(e instanceof Error ? e.message : String(e), true);
  }
}

function onIntervalFieldChange(): void {
  normalizeIntervalInputs();
}

function onNotifyOpenFieldChange(): void {
  normalizeNotifyOpenInputs();
}

function onDcCongestRepeatFieldChange(): void {
  normalizeDcCongestRepeatInputs();
}

function onUiLocaleChange(): void {
  const v = elUiLocale.value;
  if (v !== "en" && v !== "ja") return;
  setUiLocale(v);
  applyStaticI18n();
  syncUiLocaleSelect(elUiLocale);
  initDcCongestionUI();
  if (lastWorldPayload) {
    const sel = getSelectedWorlds();
    renderWorlds(lastWorldPayload, new Set(sel));
  }
}

elIntervalMin.addEventListener("change", onIntervalFieldChange);
elIntervalSec.addEventListener("change", onIntervalFieldChange);
elNotifyOpenMin.addEventListener("change", onNotifyOpenFieldChange);
elNotifyOpenSec.addEventListener("change", onNotifyOpenFieldChange);
elNotifyDcCongestMin.addEventListener("change", onDcCongestRepeatFieldChange);
elNotifyDcCongestSec.addEventListener("change", onDcCongestRepeatFieldChange);

elLocale.addEventListener("change", () => {
  syncCustomVisibility();
});

elCloseToTray.addEventListener("change", () => {
  void (async () => {
    try {
      await invoke("set_close_to_tray", { value: elCloseToTray.checked });
    } catch {
      /* plain browser */
    }
  })();
});

document.getElementById("btn-fetch")?.addEventListener("click", () => {
  void fetchWorlds();
});
document.getElementById("btn-save")?.addEventListener("click", () => {
  void saveNotificationConfig();
});
document.getElementById("btn-all")?.addEventListener("click", () => {
  elList.querySelectorAll<HTMLInputElement>(".dc-worlds input[type=checkbox]").forEach((cb) => {
    cb.checked = true;
  });
});
document.getElementById("btn-none")?.addEventListener("click", () => {
  elList.querySelectorAll<HTMLInputElement>(".dc-worlds input[type=checkbox]").forEach((cb) => {
    cb.checked = false;
  });
});

function openSettingsModal(): void {
  elSettingsModal.classList.remove("is-hidden");
}

async function saveAppConfig(): Promise<void> {
  try {
    const raw = await invoke<string>("read_watch_config");
    const cfg = JSON.parse(raw || "{}") as Record<string, unknown>;
    cfg.close_to_tray = elCloseToTray.checked;
    cfg.notification_persistent = elNotifyPersistent.checked;
    cfg.notification_sounds = buildNotificationSoundsForSave();
    cfg.notification_volume = notificationVolume;
    await invoke("save_watch_config", { json: JSON.stringify(cfg, null, 2) });
    try {
      await invoke("restart_crawler");
    } catch {
      /* daemon unavailable in plain browser */
    }
  } catch {
    /* plain browser or first launch */
  }
}

function closeSettingsModal(): void {
  elSettingsModal.classList.add("is-hidden");
  void saveAppConfig();
}

elBtnSettings.addEventListener("click", openSettingsModal);
elBtnModalClose.addEventListener("click", closeSettingsModal);
elSettingsModal.addEventListener("click", (ev) => {
  if (ev.target === elSettingsModal) closeSettingsModal();
});
document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && !elSettingsModal.classList.contains("is-hidden")) {
    closeSettingsModal();
  }
});

applyStaticI18n();
syncUiLocaleSelect(elUiLocale);
initDcCongestionUI();
initSoundRows();
elUiLocale.addEventListener("change", onUiLocaleChange);

void loadSavedConfig().then(() => {
  void fetchWorlds();
});
