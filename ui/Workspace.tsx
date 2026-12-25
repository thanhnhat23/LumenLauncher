import { tr } from "./i18n";
import { useState, useEffect, useRef, useMemo, type ReactNode } from "react";
import {
  Box,
  Layers,
  Sun,
  Images,
  Globe2,
  Terminal,
  ScrollText,
  NotebookPen,
  Server,
  Component,
  ChevronRight,
  ChevronDown,
  FolderOpen,
  Play,
  ArrowDown,
  Search,
  Copy,
  Download,
  Archive,
  Pin,
  Plus,
  Grid2X2,
  List,
  FolderInput,
  ExternalLink,
  ArrowUpRight,
  Clock3,
  Check,
  SlidersHorizontal,
  ChevronLeft,
  SquareArrowOutUpRight,
  Trash2,
  Settings2,
  HardDrive,
  Monitor,
  RefreshCw,
  FileText,
  BookOpen,
  PackageOpen,
  History,
  Ellipsis,
  ArrowRight,
  ChevronsUpDown,
} from "lucide-react";
import {
  call,
  hours,
  dateLabel,
  type Launch,
  type Overview,
  type Screen,
  type Library,
  type Mod,
  type Instance,
} from "./api";
import { Scenery } from "./Scenery";
import "./packs.css";
import { Packs } from "./Packs";
import { Pencil } from "lucide-react";
import { Create } from "./Create";
import { Icon, Modal, Switch } from "./shared";
type Props = Screen & {
  lib: Library;
  choose: (id: string) => void;
  play: Launch;
  reload: () => void;
  info?: Overview;
  running: string;
  mods: Mod[];
  make: (v: string) => void;
  profile: number;
};
export const editor = [
  ["version", tr("version"), Component],
  ["mods", tr("mods"), Box],
  ["resourcepacks", tr("resource_packs"), Layers],
  ["shaderpacks", tr("shaders"), Sun],
  ["saves", tr("worlds"), Globe2],
  ["servers", tr("server"), Server],
  ["screenshots", tr("screenshots"), Images],
  ["notes", tr("notes"), NotebookPen],
  ["console", tr("minecraft_log"), Terminal],
  ["history", tr("other_logs"), ScrollText],
] as const;
const themes = [
  ["#9bdb77", "#5dab5c", "#a57148", "#664838"],
  ["#9ebcff", "#6365cc", "#444079", "#302c50"],
  ["#f6c470", "#e48b54", "#9a503c", "#562e37"],
  ["#7ee2d2", "#36aaae", "#266377", "#1b4159"],
];
export function Brick({ type = 0 }: { type?: number }) {
  const c = themes[type % 4];
  return (
    <svg viewBox="0 0 40 44" className="brick" aria-hidden="true" stroke="none">
      <path fill={c[2]} d="M1 11 20 21V43L1 33Z" />
      <path fill={c[3]} d="M20 21 39 11V33L20 43Z" />
      <path
        fill={c[1]}
        d="M1 11 20 20 39 11V19L33 22V25L28 28V24L20 29 14 26V30L9 27V22L1 18Z"
      />
      <path opacity=".19" d="M20 20 39 11V20L33 23V26L28 28V25L20 29Z" />
      <path fill={c[0]} d="M1 11 20 1 39 11 20 21Z" />
      <path
        opacity=".42"
        fill={c[1]}
        d="M8 11 15 7 20 10 13 14ZM20 15 26 12 31 14 25 17ZM19 6 22 4 27 7 24 9Z"
      />
      <path
        opacity=".26"
        fill="#fff"
        d="M4 22 8 24V28L4 26ZM13 32 17 34V38L13 36ZM24 31 28 29V33L24 35ZM33 26 37 24V28L33 30Z"
      />
    </svg>
  );
}
function rows(lib: Library, q: string) {
  const map = new Map<string, Instance[]>();
  for (const i of [...lib.instances].sort(
    (a, b) => Number(!!b.pin) - Number(!!a.pin),
  )) {
    if (
      ![i.name, i.version, i.loader, i.group]
        .join(" ")
        .toLowerCase()
        .includes(q.trim().toLowerCase())
    )
      continue;
    const key = i.group || tr("ungrouped");
    if (!map.has(key)) map.set(key, []);
    map.get(key)!.push(i);
  }
  return Array.from(map);
}
function pick(opts: Props, i: Instance) {
  opts.choose(i.id);
  opts.go("mods");
}
export function Home(p: Props & { playButton: ReactNode; loaded: boolean }) {
  const { i, mods, info, go, run, play, lib, choose, running, profile } = p;
  const [switching, show] = useState(false),
    [world, setWorld] = useState("");
  const active = mods.filter((m) => m.active);
  const icons = active.filter((m) => m.icon).slice(0, 5);
  const links = [
    ["mods", tr("mods"), Box, p.loaded ? active.length : null, tr("enabled")],
    [
      "resourcepacks",
      tr("resource_packs"),
      Layers,
      info?.packs,
      tr("in_folder"),
    ],
    [
      "shaderpacks",
      tr("shaders"),
      Sun,
      info?.shaders,
      info?.iris?.active ? tr("iris_enabled") : tr("in_folder"),
    ],
    ["screenshots", tr("screenshots"), Images, info?.shots, tr("saved_images")],
  ] as const;
  return (
    <main className="landing scroll">
      <section className="vista">
        <Scenery />
        <div className="shade" />
        <div className="hero-copy">
          <button className="instance-switch" onClick={() => show(true)}>
            <Brick />
            Minecraft Java Edition
            <ChevronsUpDown />
          </button>
          <h1 title={i.name}>{i.name}</h1>
          <div className="metrics">
            <Box />
            {i.version}
            <b />
            {i.loader}
            <b />
            <Clock3 />
            {hours(i.seconds)}
          </div>
          <div className="launchline">
            {p.playButton}
            <button onClick={() => go("mods")}>
              <SlidersHorizontal />
              {tr("manage")}
            </button>
            <Icon label={tr("game_folder")} onClick={() => run("folder")}>
              <FolderOpen />
            </Icon>
          </div>
        </div>
        <div className="sky-meta">
          <span>{tr("last_played")}</span>
          {dateLabel(i.last)}
        </div>
      </section>
      <div className="deck">
        <div className="collection">
          <div className="section-title">
            <h2>{tr("your_content")}</h2>
            <button className="text-link" onClick={() => go("discover")}>
              <Plus />
              {tr("add_content")}
            </button>
          </div>
          <div className="landing-list">
            {links.map(([id, title, I, n, sub], j) => (
              <button
                key={id}
                aria-label={title}
                className={"collection-item tone" + j}
                onClick={() => go(id)}
              >
                <span className="tileicon">
                  <I />
                </span>
                <span>
                  {title}
                  <small>{sub}</small>
                </span>
                {j === 0 && (
                  <div className="iconstack">
                    {icons.map((m) => (
                      <img alt="" key={m.file} src={m.icon!} />
                    ))}
                  </div>
                )}
                {j === 2 && info?.iris?.active && (
                  <span className="shadertitle truncate">
                    {info.iris.pack?.replace(/\.zip$/, "")}
                  </span>
                )}
                <b>{n ?? "—"}</b>
                <ChevronRight />
              </button>
            ))}
          </div>
        </div>
        <div className="recent">
          <div className="section-title">
            <h2>{tr("recent_worlds")}</h2>
            <button className="text-link" onClick={() => go("saves")}>
              {tr("view_all")}
              <ArrowRight />
            </button>
          </div>
          <div className="world-list">
            {info?.worlds?.length ? (
              info.worlds.slice(0, 2).map((w) => (
                <button
                  key={w.name}
                  className="worldrow"
                  onClick={() => setWorld(w.name)}
                >
                  {w.icon ? <img src={w.icon} alt="" /> : <Brick />}
                  <span className="truncate">
                    {w.name}
                    <small>{dateLabel(w.date)}</small>
                  </span>
                  <Play fill="currentColor" />
                </button>
              ))
            ) : (
              <button className="worldrow" onClick={() => go("saves")}>
                <Brick />
                <span>
                  {info ? tr("no_worlds_yet") : tr("reading_worlds")}
                  <small>{tr("open_saves_folder")}</small>
                </span>
                <ChevronRight />
              </button>
            )}
          </div>
          <div className="section-title shortcuts">
            <h2>{tr("quick_access")}</h2>
          </div>
          <div className="quick">
            {[editor[5], editor[8], editor[7]].map(([id, title, I]) => (
              <button key={id} onClick={() => go(id)}>
                <I />
                {id === "console" ? tr("logs") : title}
              </button>
            ))}
          </div>
        </div>
      </div>
      {switching && (
        <Modal title={tr("select_instance")} close={() => show(false)}>
          {lib.instances.map((x) => (
            <button
              key={x.id}
              className="line"
              onClick={() => {
                choose(x.id);
                show(false);
              }}
            >
              {x.name} · {x.loader}
              {x.id === i.id && <Check />}
            </button>
          ))}
          <button
            onClick={() => {
              show(false);
              p.make("custom");
            }}
          >
            <Plus />
            {tr("create_instance")}
          </button>
        </Modal>
      )}
      {world && (
        <Modal title={world} close={() => setWorld("")}>
          <p>
            {i.name} · {i.loader}
            {tr("opening_a_world_directly_requires_minecraft")}
          </p>
          <button onClick={() => run("world", { file: world })}>
            <Archive />
            {tr("back_up_zip")}
          </button>
          <button
            disabled={
              p.busy || !!running || (!lib.profiles.length && profile !== -1)
            }
            className="primary"
            onClick={() => {
              play(i.id, { world });
              setWorld("");
            }}
          >
            <Play />
            {tr("enter_world")}
          </button>
        </Modal>
      )}
    </main>
  );
}
export function LibraryView(p: Props) {
  const { lib, play, choose, run, busy, make, reload, notify } = p;
  const [q, search] = useState(""),
    [grid, layout] = useState(localStorage.shelf !== "list"),
    [selected, pickId] = useState(p.i?.id),
    [modal, open] = useState(""),
    [group, setGroup] = useState(""),
    [fold, setFold] = useState<string[]>([]);
  const groups = rows(lib, q),
    all = groups.flatMap((g) => g[1]),
    x = all.find((y) => y.id === selected) ?? all[0];
  async function store(key: string, value: string | boolean) {
    if (!x) return;
    try {
      await call("store", x.id, { key, value });
      reload();
      open("");
    } catch (e) {
      notify(String(e));
    }
  }
  return (
    <div className="library">
      <section className="shelves scroll">
        <div className="line">
          <h2>
            {tr("library")} <em>{lib.instances.length}</em>
          </h2>
          <div className="flex gap-2">
            <button onClick={() => make("import")}>
              <FolderInput />
              {tr("import_pack")}
            </button>
            <button className="primary" onClick={() => make("custom")}>
              <Plus />
              {tr("create_instance")}
            </button>
          </div>
        </div>
        <div className="line">
          <label className="search flex-1">
            <Search />
            <input
              placeholder={tr("search_name_group_version_or_loader")}
              value={q}
              onChange={(e) => search(e.target.value)}
            />
          </label>
          <Icon
            label={grid ? tr("list_view") : tr("grid_view")}
            onClick={() => {
              localStorage.shelf = grid ? "list" : "grid";
              layout(!grid);
            }}
          >
            {grid ? <List /> : <Grid2X2 />}
          </Icon>
          <Icon
            label={tr("instance_folder")}
            onClick={() => run("instancesFolder")}
          >
            <FolderOpen />
          </Icon>
          <Icon label={tr("scan_library")} onClick={reload}>
            <RefreshCw />
          </Icon>
        </div>
        {!all.length && (
          <p>
            {q ? tr("instance_not_found") : tr("create_or_import_a_pack_to")}
          </p>
        )}
        {groups.map(([key, items]) => (
          <section key={key}>
            <button
              className="group-label"
              aria-expanded={!fold.includes(key)}
              onClick={() =>
                setFold(
                  fold.includes(key)
                    ? fold.filter((v) => v !== key)
                    : fold.concat(key),
                )
              }
            >
              <ChevronDown />
              {key}
              <small>{items.length}</small>
            </button>
            {!fold.includes(key) && (
              <div className={grid ? "shelf-grid" : "shelf-list"}>
                {items.map((v, j) => (
                  <button
                    className="instance-card"
                    aria-pressed={v.id === x?.id}
                    key={v.id}
                    onClick={() => pickId(v.id)}
                    onDoubleClick={() => choose(v.id)}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      pickId(v.id);
                      open(tr("actions"));
                    }}
                  >
                    <Brick type={j} />
                    <span className="truncate">
                      {v.name}
                      <small>
                        {v.version} · {v.loader.split(" ")[0]}
                      </small>
                    </span>
                    {v.pin && <Pin />}
                  </button>
                ))}
              </div>
            )}
          </section>
        ))}
        {!!lib.archived.length && <h3>{tr("archived")}</h3>}
        {lib.archived.map((v) => (
          <div className="line" key={v}>
            {v}
            <button onClick={() => run("restore", { file: v }, true)}>
              {tr("restore")}
            </button>
          </div>
        ))}
        <div className="library-footer">
          <button className="text-link" onClick={() => run("vault")}>
            <Archive />
            {tr("backups")}
          </button>
          <span>
            {tr("total_time_2")}{" "}
            {hours(lib.instances.reduce((a, b) => a + b.seconds, 0))}
          </span>
        </div>
      </section>
      {x && (
        <aside className="inspector scroll">
          <div className="instance-art">
            <Scenery />
            <Brick />
          </div>
          <h2 className="truncate">{x.name}</h2>
          <p>
            {x.version} · {x.loader}
          </p>
          <small>{hours(x.seconds)}</small>
          <button
            disabled={busy || !!p.running}
            className="primary"
            onClick={() => play(x.id)}
          >
            <Play fill="currentColor" />
            {tr("play")}
          </button>
          <button onClick={() => pick(p, x)}>
            <SlidersHorizontal />
            {tr("manage_instance")}
          </button>
          <button onClick={() => choose(x.id)}>
            <ArrowUpRight />
            {tr("play_page")}
          </button>
          <button onClick={() => run("folder", {}, false, x.id)}>
            <FolderOpen />
            {tr("folder")}
          </button>
          <button onClick={() => store("pin", !x.pin)}>
            <Pin />
            {x.pin ? tr("unpin") : tr("pin_to_top")}
          </button>
          <button
            onClick={() => {
              setGroup(x.group || "");
              open(tr("change_group"));
            }}
          >
            <Layers />
            {tr("change_group")}
          </button>
          <button
            onClick={() => {
              setGroup(x.name);
              open(tr("rename"));
            }}
          >
            <Pencil />
            {tr("rename")}
          </button>
          {x.source && (
            <button onClick={() => make("source:" + x.id)}>
              <Download />
              {tr("modpack_version")}
            </button>
          )}
          <button onClick={() => run("shortcut", {}, false, x.id)}>
            <SquareArrowOutUpRight />
            {tr("create_offline_shortcut")}
          </button>
          <button onClick={() => run("duplicate", {}, true, x.id)}>
            <Copy />
            {tr("copy")}
          </button>
          <button
            title={tr("copy_settings_and_mods_without_worlds")}
            disabled={busy}
            onClick={() => run("template", {}, true, x.id)}
          >
            <Layers />
            {tr("use_as_template")}
          </button>
          <button onClick={() => run("export", {}, false, x.id)}>
            <Download />
            {tr("export_zip")}
          </button>
          <button onClick={() => open(tr("archive_instance"))}>
            <Archive />
            {tr("archive")}
          </button>
        </aside>
      )}
      {modal && x && (
        <Modal title={modal + " · " + x.name} close={() => open("")}>
          {modal === tr("rename") ? (
            <>
              <label>
                {tr("name_shown_in_lumen")}
                <input
                  maxLength={60}
                  autoFocus
                  value={group}
                  onChange={(e) => setGroup(e.target.value)}
                />
              </label>
              <p>{tr("leave_blank_for_the_original_name")}</p>
              <button
                className="primary"
                onClick={() => store("alias", group.trim())}
              >
                {tr("save")}
              </button>
            </>
          ) : modal === tr("change_group") ? (
            <>
              <label>
                {tr("group")}
                <input
                  autoFocus
                  value={group}
                  onChange={(e) => setGroup(e.target.value)}
                  placeholder={tr("leave_blank_to_remove_group")}
                />
              </label>
              {[
                ...new Set(lib.instances.map((v) => v.group).filter(Boolean)),
              ].map((v) => (
                <button key={v} onClick={() => setGroup(v!)}>
                  {v}
                </button>
              ))}
              <button
                className="primary"
                onClick={() => store("group", group.trim())}
              >
                {tr("save")}
              </button>
            </>
          ) : modal === tr("actions") ? (
            <>
              <button onClick={() => pick(p, x)}>{tr("manage")}</button>
              <button onClick={() => run("folder", {}, false, x.id)}>
                {tr("folder")}
              </button>
              <button
                onClick={() => {
                  setGroup(x.group || "");
                  open(tr("change_group"));
                }}
              >
                {tr("change_group")}
              </button>
              <button onClick={() => store("pin", !x.pin)}>
                {x.pin ? tr("unpin") : "Ghim"}
              </button>
            </>
          ) : (
            <>
              <p>{tr("move_out_of_the_shared_library")}</p>
              <button
                disabled={busy}
                onClick={async () => {
                  if (await run("archive", {}, true, x.id)) open("");
                }}
              >
                {tr("archive")}
              </button>
            </>
          )}
        </Modal>
      )}
    </div>
  );
}

export function NewInstance(p: Props & { initial: string }) {
  const original = p.initial.startsWith("source:")
    ? p.lib.instances.find((x) => x.id === p.initial.slice(7))
    : undefined;
  const [mode, set] = useState(original?.source?.site || p.initial),
    [file, change] = useState(""),
    [group, groupBy] = useState("");
  const [installing, lock] = useState(false);
  const close = () => p.make("");
  const providers = ["Modrinth", "CurseForge", "ATLauncher", "FTB", "Technic"];
  const choose = async () => {
    try {
      const path = await call<string | null>("pickArchive");
      if (path) change(path);
    } catch (e) {
      p.notify(String(e));
    }
  };
  return (
    <Modal
      title={tr("create_instance")}
      close={() => {
        if (!installing) close();
        else p.notify(tr("cancel_the_download_before_closing"));
      }}
    >
      <div className="creator">
        <div className="create-menu" inert={installing}>
          <button
            aria-pressed={mode === "custom"}
            onClick={() => set("custom")}
          >
            <Component />
            {tr("custom")}
          </button>
          <button
            aria-pressed={mode === "import"}
            onClick={() => set("import")}
          >
            <FolderInput />
            {tr("import_pack")}
          </button>
          <small>{tr("modpack_catalog")}</small>
          {providers.map((v, j) => (
            <button key={v} aria-pressed={mode === v} onClick={() => set(v)}>
              <span aria-hidden="true" className={"vendor v" + j}>
                {v[0]}
              </span>
              {v}
            </button>
          ))}
        </div>
        <div className="create-body">
          {["ATLauncher", "FTB", "Technic"].includes(mode) ? (
            <Packs
              original={original?.source?.site === mode ? original : undefined}
              key={mode}
              site={mode}
              group={group}
              run={p.run}
              close={close}
              lock={lock}
            />
          ) : mode === "custom" ? (
            <Create
              run={(op, args, refresh) =>
                p.run(op, { ...args, group }, refresh)
              }
              notify={p.notify}
              busy={p.busy}
              close={close}
            />
          ) : (
            <>
              {mode !== "import" && (
                <>
                  <h2>{mode}</h2>
                  <p>
                    {mode === "Modrinth"
                      ? tr("download_a_mrpack_or_choose_one")
                      : tr("open_the_provider_catalog_import_a")}
                  </p>
                  <div className="flex gap-2">
                    <button onClick={() => p.run("providers", { site: mode })}>
                      {tr("open")} {mode}
                      <ExternalLink />
                    </button>
                    {p.i && ["Modrinth", "CurseForge"].includes(mode) && (
                      <button
                        onClick={() => {
                          sessionStorage.discovery = mode;
                          p.go("discover");
                          close();
                        }}
                      >
                        {tr("discover_modpacks")}
                      </button>
                    )}
                  </div>
                </>
              )}
              <label>
                {tr("prism_zip_or_mrpack")}
                <input
                  placeholder={tr("file_path")}
                  value={file}
                  onChange={(e) => change(e.target.value)}
                />
              </label>
              <div className="line">
                <button onClick={choose}>
                  <FolderOpen />
                  {tr("choose_file")}
                </button>
                <button
                  className="primary"
                  disabled={!file.trim() || p.busy}
                  onClick={async () => {
                    if (await p.run("import", { file, group }, true)) close();
                  }}
                >
                  {tr("import_to_library")}
                </button>
              </div>
              <p>{tr("import_only_trusted_packs_curseforge_zip")}</p>
            </>
          )}
          <label className="group-entry">
            {tr("group")}
            <input
              disabled={installing}
              maxLength={48}
              value={group}
              placeholder={tr("ungrouped")}
              onChange={(e) => groupBy(e.target.value)}
            />
          </label>
        </div>
      </div>
    </Modal>
  );
}
type Host = { name: string; ip: string };
function ConsolePane({ i, notify, run, tab }: Props & { tab: string }) {
  const [draft, review] = useState<string>(),
    [link, setLink] = useState(""),
    [sending, send] = useState(false);
  const [keys, update] = useState<string[]>([]),
    [selected, set] = useState(tab === "console" ? "Lumen" : ""),
    [live, follow] = useState(tab === "console"),
    [wrap, toggle] = useState(true),
    [q, search] = useState(""),
    [text, write] = useState(""),
    [filter, level] = useState("all"),
    [start, clear] = useState(""),
    [error, report] = useState("");
  const pre = useRef<HTMLPreElement>(null);
  useEffect(() => {
    let alive = true;
    call<string[]>("logList", i.id)
      .then((v) => {
        if (alive) {
          update(v || []);
          if (tab === "history") set(v?.[0] || "");
        }
      })
      .catch((e) => report(String(e)));
    return () => {
      alive = false;
    };
  }, [i.id, tab]);
  useEffect(() => {
    let alive = true,
      t = 0;
    async function read() {
      if (!selected) return;
      if (!document.hidden)
        try {
          const s = await call<string>("logTail", i.id, { file: selected });
          if (alive) {
            write(s);
            report("");
          }
        } catch (e) {
          if (alive) report(String(e));
        }
      if (alive && live) t = window.setTimeout(read, 1800);
    }
    void read();
    return () => {
      alive = false;
      clearTimeout(t);
    };
  }, [selected, live, i.id]);
  const lines = useMemo(() => {
    const data =
      start && text.startsWith(start) ? text.slice(start.length) : text;
    return data
      .split("\n")
      .filter(
        (l) =>
          l &&
          (filter === "all" || /WARN|ERROR|FATAL|Exception/i.test(l)) &&
          l.toLowerCase().includes(q.toLowerCase()),
      )
      .slice(-1400);
  }, [text, start, filter, q]);
  useEffect(() => {
    if (live && !q && pre.current)
      pre.current.scrollTop = pre.current.scrollHeight;
  }, [lines, live, q]);
  return (
    <div className="logpage">
      {draft !== undefined && (
        <Modal
          title={tr("share_log")}
          close={() => {
            if (!sending) review(undefined);
          }}
        >
          {link ? (
            <>
              <p>{tr("link_created")}</p>
              <input
                readOnly
                value={link}
                onFocus={(e) => e.currentTarget.select()}
              />
              <button
                onClick={async () => {
                  try {
                    await navigator.clipboard.writeText(link);
                    review(undefined);
                    notify(tr("link_copied"));
                  } catch {
                    notify(tr("select_link_to_copy"));
                  }
                }}
              >
                {tr("copy_link")}
              </button>
            </>
          ) : (
            <>
              <p>{tr("only_the_text_below_goes_to")}</p>
              <textarea
                className="review"
                value={draft}
                onChange={(e) => review(e.target.value)}
              />
              <button
                className="primary"
                disabled={sending || !draft.trim()}
                onClick={async () => {
                  send(true);
                  try {
                    setLink(
                      await call("shareLog", i.id, {
                        body: draft,
                        confirmed: true,
                      }),
                    );
                  } catch (e) {
                    review(undefined);
                    notify(String(e));
                  } finally {
                    send(false);
                  }
                }}
              >
                {sending ? tr("loading") : tr("send_this_text_to_mclo_gs")}
              </button>
            </>
          )}
        </Modal>
      )}
      <div className="line">
        <div className="logtabs">
          {["Lumen", ...keys].map((v) => (
            <button
              key={v}
              aria-pressed={selected === v}
              onClick={() => {
                set(v);
                clear("");
                write("");
                follow(!v.endsWith(".gz") && tab === "console");
              }}
            >
              {v.replace("logs/", "")}
            </button>
          ))}
        </div>
        <Icon
          label={tr("log_folder")}
          onClick={() =>
            run(selected === "Lumen" ? "folder" : "logFolder", { dir: "logs" })
          }
        >
          <FolderOpen />
        </Icon>
      </div>
      <div className="line logtools">
        <Switch label={tr("follow")} on={live} onChange={() => follow(!live)} />
        <Switch
          label={tr("wrap_lines")}
          on={wrap}
          onChange={() => toggle(!wrap)}
        />
        <div className="flex-1" />
        <Icon
          label={tr("copy_visible_text")}
          onClick={async () => {
            try {
              await navigator.clipboard.writeText(lines.join("\n"));
              notify(tr("copied"));
            } catch {
              notify(tr("clipboard_unavailable"));
            }
          }}
        >
          <Copy />
        </Icon>
        <Icon
          label={tr("preview_before_sharing")}
          onClick={() => {
            setLink("");
            review(
              lines
                .join("\n")
                .replace(/[A-Z]:[\\/]Users[\\/][^\\/\s]+/gi, "<USER>")
                .replace(/\b(?:\d{1,3}\.){3}\d{1,3}\b/g, "<IP>"),
            );
          }}
        >
          <ExternalLink />
        </Icon>
        <Icon
          label={tr("clear_screen")}
          onClick={() => clear(start ? "" : text)}
        >
          {start ? <History /> : <Trash2 />}
        </Icon>
        <Icon
          label={tr("scroll_to_bottom")}
          onClick={() => {
            if (pre.current) pre.current.scrollTop = pre.current.scrollHeight;
          }}
        >
          <ArrowDown />
        </Icon>
      </div>
      <pre
        className="terminal"
        ref={pre}
        style={{ whiteSpace: wrap ? "pre-wrap" : "pre" }}
      >
        {error ||
          (!lines.length
            ? selected
              ? tr("no_matching_lines")
              : tr("no_log_files")
            : lines.map((l, k) => (
                <span
                  key={k}
                  className={
                    /ERROR|FATAL|Exception/i.test(l)
                      ? "bad"
                      : /WARN/.test(l)
                        ? "warning"
                        : ""
                  }
                >
                  {l + "\n"}
                </span>
              )))}
      </pre>
      <div className="line">
        <label className="search flex-1">
          <Search />
          <input
            aria-label={tr("filter_logs")}
            placeholder={tr("search_logs")}
            type="search"
            value={q}
            onChange={(e) => search(e.target.value)}
          />
        </label>
        <button onClick={() => level(filter === "all" ? "issues" : "all")}>
          {filter === "all" ? tr("errors_and_warnings_only") : tr("all")}
        </button>
        <small>
          {lines.length} {tr("latest_lines")}
        </small>
      </div>
    </div>
  );
}
export function Manager(p: Props & { tab: string }) {
  const { i, run, play, info, go, tab, notify, busy } = p;
  const [notes, change] = useState(""),
    [recent, update] = useState<Host[]>([]),
    [saved, show] = useState<Host[]>([]),
    [name, rename] = useState(""),
    [ip, address] = useState(""),
    [ready, loaded] = useState(false),
    [base, reset] = useState("");
  const [versionMode, versionDialog] = useState(""),
    [request, hold] = useState<import("./api").Args>();
  const draft = "notes." + i.id;
  useEffect(() => {
    let alive = true;
    call<{ notes?: string; servers?: Host[] }>("workspace", i.id)
      .then((v) => {
        if (alive) {
          reset(v?.notes || "");
          change(localStorage.getItem(draft) ?? v?.notes ?? "");
          show(v?.servers || []);
          loaded(true);
        }
      })
      .catch((e) => notify(String(e)));
    if (tab === "servers")
      call<Host[]>("servers", i.id)
        .then((v) => alive && update(v || []))
        .catch((e) => notify(String(e)));
    return () => {
      alive = false;
    };
  }, [i.id, tab]);
  async function store(key: string, value: Host[] | string) {
    try {
      await call("store", i.id, { key, value });
      if (typeof value === "string") {
        reset(value);
        if (localStorage[draft] === value) localStorage.removeItem(draft);
        notify(tr("notes_saved"));
      } else {
        show(value);
        rename("");
        address("");
      }
    } catch (e) {
      notify(String(e));
    }
  }
  if (tab === "console" || tab === "history") return <ConsolePane {...p} />;
  if (tab === "notes")
    return (
      <div className="notebook">
        <textarea
          aria-label={tr("notes")}
          disabled={!ready}
          maxLength={15000}
          value={notes}
          onChange={(e) => {
            change(e.target.value);
            localStorage[draft] = e.target.value;
          }}
          placeholder={tr("record_settings_coordinates_or_changes_for")}
        />
        <div className="line">
          <small>
            {notes === base ? tr("saved") : tr("local_draft")} · {notes.length}{" "}
            {tr("characters")}
          </small>
          <button
            disabled={!ready || base === notes}
            className="primary"
            onClick={() => store("notes", notes)}
          >
            {tr("save_notes")}
          </button>
        </div>
      </div>
    );
  if (tab === "servers")
    return (
      <div className="manager-content scroll">
        <form
          className="line"
          onSubmit={(e) => {
            e.preventDefault();
            if (ip.trim())
              void store("servers", [
                ...saved,
                { name: name.trim() || ip.trim(), ip: ip.trim() },
              ]);
          }}
        >
          <input
            aria-label={tr("server_name")}
            placeholder={tr("server_name")}
            value={name}
            onChange={(e) => rename(e.target.value)}
          />
          <input
            className="flex-1"
            placeholder={tr("address_or_host_port")}
            aria-label={tr("server_address")}
            value={ip}
            onChange={(e) => address(e.target.value)}
          />
          <button className="primary" disabled={!ready || !ip.trim()}>
            {tr("save")}
          </button>
        </form>
        {[[saved, "Lumen"], [recent, "Minecraft · servers.dat"] as const].map(
          ([_, key], index) => {
            const list = index ? recent : saved;
            return (
              <div key={String(key)}>
                <h3>{String(key)}</h3>
                {!list.length && <p>{tr("no_servers_yet")}</p>}
                {list.map((v, k) => (
                  <div className="line panel" key={k}>
                    <Server />
                    <span className="truncate flex-1">
                      {v.name}
                      <small>{v.ip}</small>
                    </span>
                    {!index && (
                      <Icon
                        label={tr("remove_from_lumen")}
                        onClick={() =>
                          store(
                            "servers",
                            saved.filter((_, j) => j !== k),
                          )
                        }
                      >
                        <Trash2 />
                      </Icon>
                    )}
                    <button
                      disabled={
                        busy ||
                        !!p.running ||
                        (!p.lib.profiles.length && p.profile !== -1)
                      }
                      onClick={() => play(i.id, { server: v.ip })}
                    >
                      {tr("connect")}
                    </button>
                  </div>
                ))}
              </div>
            );
          },
        )}
      </div>
    );
  return (
    <div className="manager-content scroll">
      {versionMode === "change" && (
        <Modal title={tr("select_version")} close={() => versionDialog("")}>
          <Create
            editing
            run={async (_, args) => {
              hold(args);
              versionDialog("confirm");
              return false;
            }}
            notify={notify}
            busy={busy}
            close={() => versionDialog("")}
          />
        </Modal>
      )}
      {["confirm", "restore"].includes(versionMode) && (
        <Modal
          title={
            versionMode === "restore"
              ? tr("restore_previous_version")
              : tr("change_version_for") + i.name + "?"
          }
          close={() => versionDialog("")}
        >
          {versionMode === "confirm" && (
            <strong>
              {String(request?.version)} · {String(request?.loader)}{" "}
              {String(request?.build)}
            </strong>
          )}
          <p>{tr("lumen_backs_up_version_settings_first")}</p>
          <button
            className="primary"
            disabled={busy}
            onClick={async () => {
              if (
                await run(
                  "version",
                  versionMode === "restore" ? { restore: true } : request,
                  true,
                )
              )
                versionDialog("");
            }}
          >
            {tr("confirm")}
          </button>
        </Modal>
      )}
      <div className="line">
        <h3>
          {i.name} · {i.loader}
        </h3>
        <button onClick={() => run("check")} disabled={busy}>
          {tr("check_library")}
        </button>
      </div>
      <div className="line">
        <button onClick={() => versionDialog("change")}>
          <Component />
          {tr("change_version_loader")}
        </button>
        <button onClick={() => versionDialog("restore")}>
          <History />
          {tr("restore_version")}
        </button>
      </div>
      {info?.components?.map((c, k) => (
        <div className="line panel" key={k}>
          <Component />
          <span className="flex-1">{c.id}</span>
          <code>{c.version || tr("automatic")}</code>
        </div>
      ))}
      <div className="panel">
        <h3>Java · {i.ram} MiB</h3>
        <code>
          {i.autoJava
            ? tr("choose_java_by_minecraft_version")
            : i.java || tr("not_configured")}
        </code>
        <div className="line">
          <button onClick={() => go("settings")}>
            {tr("change_java_and_ram")}
          </button>
          <button onClick={() => p.make("custom")}>
            {tr("create_another")}
          </button>
        </div>
      </div>
    </div>
  );
}
