import en from "./messages/en.json";
import ja from "./messages/ja.json";

export type UiLocale = "en" | "ja";

const STORAGE_KEY = "ff14-world-watch-ui-locale";

const catalogs: Record<UiLocale, Record<string, string>> = {
  en: en as Record<string, string>,
  ja: ja as Record<string, string>,
};

function detectLocale(): UiLocale {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === "ja" || saved === "en") return saved;
  } catch {
    /* private mode */
  }
  const n = navigator.language.toLowerCase();
  if (n.startsWith("ja")) return "ja";
  return "en";
}

let current: UiLocale = detectLocale();

export function getUiLocale(): UiLocale {
  return current;
}

export function setUiLocale(locale: UiLocale): void {
  current = locale;
  try {
    localStorage.setItem(STORAGE_KEY, locale);
  } catch {
    /* ignore */
  }
  document.documentElement.lang = locale === "ja" ? "ja" : "en";
}

/** Interpolate `{name}` from vars. Falls back to English then key. */
export function t(key: string, vars?: Record<string, string | number>): string {
  let s = catalogs[current][key] ?? catalogs.en[key] ?? key;
  if (vars) {
    for (const [k, v] of Object.entries(vars)) {
      s = s.replaceAll(`{${k}}`, String(v));
    }
  }
  return s;
}

function applyDataI18n(root: ParentNode = document): void {
  root.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (!key) return;
    const asHtml = el.getAttribute("data-i18n-html") === "true";
    if (asHtml) (el as HTMLElement).innerHTML = t(key);
    else el.textContent = t(key);
  });

  root.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    const key = el.getAttribute("data-i18n-placeholder");
    if (key && el instanceof HTMLInputElement) el.placeholder = t(key);
  });

  root.querySelectorAll("[data-i18n-title]").forEach((el) => {
    const key = el.getAttribute("data-i18n-title");
    if (key) el.setAttribute("title", t(key));
  });

  root.querySelectorAll("[data-i18n-aria]").forEach((el) => {
    const key = el.getAttribute("data-i18n-aria");
    if (key) el.setAttribute("aria-label", t(key));
  });

  root.querySelectorAll("[data-i18n-opt]").forEach((el) => {
    const key = el.getAttribute("data-i18n-opt");
    if (key && el instanceof HTMLOptionElement) el.textContent = t(key);
  });
}

export function applyStaticI18n(): void {
  document.documentElement.lang = current === "ja" ? "ja" : "en";
  applyDataI18n();
  document.title = t("docTitle");
}

export function syncUiLocaleSelect(select: HTMLSelectElement): void {
  select.value = current;
}
