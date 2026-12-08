import { createContext, useContext } from "react";
import strings from "../strings.json";

// The words come from crates/app/src/i18n.rs (one list for the window, tray and toasts).
export type Lang = keyof typeof strings;
export type Key = keyof (typeof strings)["en"];
export type T = Record<Key, string>;

export const table = (lang: Lang): T => strings[lang];

export const I18n = createContext<T>(strings.en);
export const useT = () => useContext(I18n);
