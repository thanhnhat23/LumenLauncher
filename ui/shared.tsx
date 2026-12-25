import { tr } from "./i18n";
import { type ReactNode } from "react";
import { X, ChevronDown, Check } from "lucide-react";
import { Dialog, DialogContent, DialogTitle } from "./components/dialog";
import { Switch as Toggle } from "./components/switch";
import { Tooltip, TooltipContent, TooltipTrigger } from "./components/tooltip";
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
} from "./components/dropdown-menu";
export function Modal({
  title,
  children,
  close,
}: {
  title: string;
  children: ReactNode;
  close: () => void;
}) {
  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) close();
      }}
    >
      <DialogContent
        showCloseButton={false}
        aria-describedby={undefined}
        className="lumen-dialog"
      >
        <section>
          <div className="line">
            <DialogTitle>{title}</DialogTitle>
            <button
              className="icon"
              aria-label={tr("close_dialog")}
              onClick={close}
            >
              <X />
            </button>
          </div>
          {children}
        </section>
      </DialogContent>
    </Dialog>
  );
}
export function Icon({
  label,
  children,
  onClick,
}: {
  label: string;
  children: ReactNode;
  onClick: () => unknown;
}) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <button className="icon" aria-label={label} onClick={onClick}>
          {children}
        </button>
      </TooltipTrigger>
      <TooltipContent sideOffset={6}>{label}</TooltipContent>
    </Tooltip>
  );
}
export function Switch({
  label,
  on,
  onChange,
}: {
  label: string;
  on: boolean;
  onChange: () => void;
}) {
  return (
    <label className="switch">
      <Toggle checked={on} aria-label={label} onCheckedChange={onChange} />
      {label}
    </label>
  );
}
const states: Record<string, string> = {
  all: tr("all"),
  on: tr("enabled"),
  off: tr("disabled"),
  error: tr("errors"),
};
export function Filter({
  value,
  change,
}: {
  value: string;
  change: (v: string) => void;
}) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <button aria-label={tr("mod_status")}>
          {states[value]}
          <ChevronDown />
        </button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start">
        {Object.entries(states).map(([key, name]) => (
          <DropdownMenuItem key={key} onSelect={() => change(key)}>
            {name}
            {value === key && <Check className="ml-auto" />}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
