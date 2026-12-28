import { useMemo } from "react";
import { create } from "zustand";
import de from "../../../locales/de.json";
import en from "../../../locales/en.json";
import es from "../../../locales/es.json";
import fr from "../../../locales/fr.json";
import id from "../../../locales/id.json";
import it from "../../../locales/it.json";
import ja from "../../../locales/ja.json";
import ko from "../../../locales/ko.json";
import pl from "../../../locales/pl.json";
import ptBR from "../../../locales/pt-BR.json";
import ru from "../../../locales/ru.json";
import tr from "../../../locales/tr.json";
import vi from "../../../locales/vi.json";
import zhCN from "../../../locales/zh-CN.json";
import zhTW from "../../../locales/zh-TW.json";

export type MessageKey = keyof typeof ko;
export type Locale =
  | "ko"
  | "en"
  | "ja"
  | "zh-CN"
  | "zh-TW"
  | "es"
  | "fr"
  | "de"
  | "pt-BR"
  | "ru"
  | "vi"
  | "id"
  | "it"
  | "pl"
  | "tr";

// Record 타입이 언어 파일 사이의 빠진 키를 typecheck에서 잡는다.
export const MESSAGES: Record<Locale, Record<MessageKey, string>> = {
  ko,
  en,
  ja,
  "zh-CN": zhCN,
  "zh-TW": zhTW,
  es,
  fr,
  de,
  "pt-BR": ptBR,
  ru,
  vi,
  id,
  it,
  pl,
  tr,
};

export const LOCALES: ReadonlyArray<{ id: Locale; label: string }> = [
  { id: "ko", label: "한국어" },
  { id: "en", label: "English" },
  { id: "ja", label: "日本語" },
  { id: "zh-CN", label: "简体中文" },
  { id: "zh-TW", label: "繁體中文" },
  { id: "es", label: "Español" },
  { id: "fr", label: "Français" },
  { id: "de", label: "Deutsch" },
  { id: "pt-BR", label: "Português (BR)" },
  { id: "ru", label: "Русский" },
  { id: "vi", label: "Tiếng Việt" },
  { id: "id", label: "Bahasa Indonesia" },
  { id: "it", label: "Italiano" },
  { id: "pl", label: "Polski" },
  { id: "tr", label: "Türkçe" },
];

const STORAGE_KEY = "munjigi.locale";

export function isLocale(value: unknown): value is Locale {
  return LOCALES.some((locale) => locale.id === value);
}

function readStoredLocale(): Locale {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    return isLocale(stored) ? stored : "ko";
  } catch {
    return "ko";
  }
}

export function hasStoredLocale(): boolean {
  try {
    return isLocale(localStorage.getItem(STORAGE_KEY));
  } catch {
    return false;
  }
}

function applyToDocument(locale: Locale) {
  document.documentElement.lang = locale;
  document.title = MESSAGES[locale]["app.name"];
}

interface LocaleState {
  locale: Locale;
  setLocale: (locale: Locale) => void;
}

export const useLocaleStore = create<LocaleState>((set) => {
  const locale = readStoredLocale();
  applyToDocument(locale);
  return {
    locale,
    setLocale: (next) => {
      try {
        localStorage.setItem(STORAGE_KEY, next);
      } catch {
        // 저장소를 못 쓰는 환경에서도 이번 실행의 언어 전환은 유지한다.
      }
      applyToDocument(next);
      set({ locale: next });
    },
  };
});

export function isMessageKey(key: string): key is MessageKey {
  return Object.hasOwn(ko, key);
}

/** 신뢰할 수 있는 값(숫자, 앱이 만든 문구)만 끼워 넣는다. 검사 대상 값은 <Message>를 쓴다. */
export type Translate = (key: MessageKey, values?: Record<string, string | number>) => string;

export function useI18n() {
  const locale = useLocaleStore((state) => state.locale);
  return useMemo(() => {
    const messages = MESSAGES[locale];
    const t: Translate = (key, values) =>
      messages[key].replace(/\{(\w+)\}/g, (placeholder, name: string) =>
        values && Object.hasOwn(values, name) ? String(values[name]) : placeholder,
      );

    const dateTime = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" });
    const relative = new Intl.RelativeTimeFormat(locale, { numeric: "auto" });
    const number = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 });

    const formatDate = (iso: string) => {
      const date = new Date(iso);
      return Number.isNaN(date.getTime()) ? t("common.unknown") : dateTime.format(date);
    };
    const formatRelative = (iso: string) => {
      const time = new Date(iso).getTime();
      if (Number.isNaN(time)) return t("common.unknown");
      const minutes = Math.round((time - Date.now()) / 60_000);
      if (minutes === 0) return t("time.now");
      if (Math.abs(minutes) < 60) return relative.format(minutes, "minute");
      const hours = Math.round(minutes / 60);
      if (Math.abs(hours) < 24) return relative.format(hours, "hour");
      return relative.format(Math.round(hours / 24), "day");
    };
    return { locale, t, formatDate, formatRelative, formatNumber: (n: number) => number.format(n) };
  }, [locale]);
}
