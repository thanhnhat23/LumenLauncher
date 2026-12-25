import { Check, Languages } from "lucide-react";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "./components/dropdown-menu";
import en from "../locales/ui/en.json";
import ja from "../locales/ui/ja.json";
import ko from "../locales/ui/ko.json";
import vi from "../locales/ui/vi.json";
const names = { en: "English", ja: "日本語", ko: "한국어", vi: "Tiếng Việt" };
type Locale = keyof typeof names;
const catalogs: Record<Locale, typeof en> = { en, ja, ko, vi };
const saved = localStorage.getItem("lumenLocale");
export const locale: Locale =
  saved && Object.hasOwn(names, saved) ? (saved as Locale) : "en";
document.documentElement.lang = locale;
export function tr(key: keyof typeof en): string {
  return catalogs[locale][key] || en[key];
}
export function LanguagePicker({ disabled }: { disabled: boolean }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <button
          className="language-picker"
          aria-label={tr("language")}
          title={tr("language")}
          disabled={disabled}
        >
          <Languages size={16} />
          {names[locale]}
        </button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        {Object.entries(names).map(([id, name]) => (
          <DropdownMenuItem
            key={id}
            lang={id}
            onSelect={() => {
              if (id !== locale) {
                localStorage.setItem("lumenLocale", id);
                window.location.reload();
              }
            }}
          >
            {name}
            {id === locale && <Check size={14} />}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
