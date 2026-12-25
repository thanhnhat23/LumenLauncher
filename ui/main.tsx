import { tr, LanguagePicker } from "./i18n";
import logo from "../icons/lumen.svg?url";
import { CircleHelp } from "lucide-react";
import {
  Home,
  Brick,
  editor,
  Manager,
  LibraryView,
  NewInstance,
} from "./Workspace";
import type { Overview, Launch } from "./api";
import { backgroundCatalog } from "./catalog";
import { TooltipProvider } from "./components/tooltip";
import {
  StrictMode,
  useState,
  useEffect,
  useRef,
  useMemo,
  lazy,
  Suspense,
} from "react";
import { createRoot } from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Play,
  LibraryBig,
  Compass,
  Gauge,
  Settings2,
  FolderOpen,
  ChevronDown,
  Check,
  Minus,
  Square,
  X,
  ChevronRight,
  Box,
  Earth,
  Layers,
  Sun,
  Images,
  Search,
  RefreshCw,
  ArrowDownToLine,
  Plus,
  Ellipsis,
  LoaderCircle,
  Copy,
  CheckCheck,
  SlidersHorizontal,
  Gamepad2,
  UserRound,
  Terminal,
  Folder,
  PanelLeft,
  Clock3,
  Boxes,
  ArrowLeft,
  Power,
} from "lucide-react";
import {
  call,
  hours,
  type Library,
  type Mod,
  type Instance,
  type Screen,
  type Run,
  type FileVersion,
} from "./api";
import { Scenery } from "./Scenery";
import { Modal, Icon, Switch, Filter } from "./shared";
import "@fontsource/be-vietnam-pro/400.css";
import "@fontsource/be-vietnam-pro/500.css";
import "@fontsource/be-vietnam-pro/600.css";
import "@fontsource/be-vietnam-pro/700.css";
import "./style.css";
import "./desktop.css";
const Other = lazy(() => import("./Pages"));
const pages = [
  ["play", Gamepad2],
  ["library", LibraryBig],
  ["manage", Boxes],
  ["discover", Compass],
  ["performance", Gauge],
  ["settings", Settings2],
] as const;
const Accounts = lazy(() => import("./Accounts"));
document.documentElement.dataset.theme = localStorage.lumenTheme || "mint";
function App() {
  const [online, setOnline] = useState(""),
    [accounts, setAccounts] = useState(false);
  useEffect(backgroundCatalog, []);
  const [lib, setLib] = useState<Library>({
      instances: [],
      profiles: [],
      archived: [],
    }),
    [id, setId] = useState(localStorage.lastInstance || ""),
    [page, setPage] = useState("play"),
    [tab, setTab] = useState("mods");
  const [mods, setMods] = useState<Mod[]>([]),
    [loaded, setLoaded] = useState(false),
    [ready, setReady] = useState(false),
    [rev, setRev] = useState(0),
    [busy, setBusy] = useState(""),
    [toast, setToast] = useState(""),
    [options, setOptions] = useState(false),
    [server, setServer] = useState(""),
    [close, setClose] = useState(localStorage.closeOnPlay !== "no"),
    [mini, setMini] = useState(localStorage.mini === "yes"),
    [help, showHelp] = useState(false);
  const [profile, setProfile] = useState(0),
    [running, setRunning] = useState(""),
    [stop, confirmStop] = useState(false),
    [making, make] = useState(""),
    [info, setInfo] = useState<Overview>();
  const i = lib.instances.find((x) => x.id === id) ?? lib.instances[0];
  const wid = i?.id ?? "";
  const lock = useRef(false),
    timeout = useRef(0);
  const notify = (s: string) => {
    clearTimeout(timeout.current);
    setToast(s);
    timeout.current = window.setTimeout(() => setToast(""), 5500);
  };
  const reload = () => setRev((v) => v + 1);
  useEffect(() => {
    let live = true;
    call<Library>("list")
      .then((l) => {
        if (live) {
          setLib(l);
          setReady(true);
          setProfile((n) => (n === -1 || l.profiles[n] ? n : 0));
        }
      })
      .catch((e) => notify(String(e)));
    return () => {
      live = false;
    };
  }, [rev]);
  useEffect(() => {
    if (!i) return;
    let live = true;
    setLoaded(false);
    setMods([]);
    localStorage.lastInstance = wid;
    call<Mod[]>("mods", wid)
      .then((v) => {
        if (live) setMods(v);
      })
      .catch((e) => notify(String(e)))
      .finally(() => {
        if (live) setLoaded(true);
      });
    return () => {
      live = false;
    };
  }, [wid, rev]);
  const run: Run = async (op, data = {}, refresh = false, instance = wid) => {
    if (lock.current) return false;
    lock.current = true;
    setBusy(op);
    try {
      const result = await call(op, instance, data);
      if (result) notify(result);
      if (refresh) reload();
      if (op === "play") {
        setRunning(instance);
        if (close) await getCurrentWindow().close();
      }
      return true;
    } catch (e) {
      notify(tr("error") + String(e));
      return false;
    } finally {
      lock.current = false;
      setBusy("");
    }
  };
  function go(name: string) {
    setOptions(false);
    if (editor.some(([v]) => v === name)) {
      setPage("manage");
      setTab(name);
    } else setPage(name);
  }
  function choose(instance: string) {
    setServer("");
    setId(instance);
    go("play");
  }
  useEffect(() => {
    let alive = true,
      t = 0;
    async function watch() {
      try {
        const id = await call<string | null>("running");
        if (alive) {
          setRunning(id || "");
          if (id) t = window.setTimeout(watch, 1600);
        }
      } catch {}
    }
    void watch();
    return () => {
      alive = false;
      clearTimeout(t);
    };
  }, [running]);
  useEffect(() => {
    let live = true;
    setInfo(undefined);
    if (wid)
      call<Overview>("dashboard", wid)
        .then((d) => {
          if (live && d) setInfo(d);
        })
        .catch((e) => notify(String(e)));
    return () => {
      live = false;
    };
  }, [wid, rev, running]);
  const play: Launch = (instance = wid, target) => {
    if (running) {
      confirmStop(true);
      return;
    }
    void run(
      "play",
      {
        server: target ? target.server || "" : instance === wid ? server : "",
        world: target?.world || "",
        index: profile,
        online: profile === -1,
        demo: profile >= 0 && !lib.profiles.length,
      },
      false,
      instance,
    );
  };
  const shared: Screen = { i, go, busy: !!busy, run, notify };
  const account = profile === -1 ? online : (lib.profiles[profile] ?? "Demo");
  const closePref = (
    <Switch
      on={close}
      onChange={() => {
        localStorage.closeOnPlay = close ? "no" : "yes";
        setClose(!close);
      }}
      label={tr("close_lumen_on_launch")}
    />
  );
  const tools = {
    ...shared,
    lib,
    mods,
    choose,
    play,
    reload,
    profile,
    setProfile,
    closePref,
    openAccount: () => setAccounts(true),
    info,
    running,
    make,
  };
  const nav = page === "settings" ? "settings" : page;
  const playButton = (
    <div className={"play" + (running ? " halt" : "")}>
      <button disabled={!!busy} onClick={() => play()}>
        {busy === "play" ? (
          <LoaderCircle className="spin" />
        ) : running ? (
          <Square fill="currentColor" />
        ) : (
          <Play fill="currentColor" />
        )}
        {busy === "play"
          ? tr("launching")
          : running
            ? tr("stop_game")
            : profile === -1 || lib.profiles.length
              ? tr("play_now")
              : tr("play_demo")}
      </button>
      <Icon label={tr("launch_options")} onClick={() => setOptions(true)}>
        <ChevronDown />
      </Icon>
    </div>
  );
  useEffect(() => {
    function keys(e: KeyboardEvent) {
      if (document.querySelector("[role=dialog],[role=menu]") || e.repeat)
        return;
      if (e.ctrlKey && e.key.toLowerCase() === "n") {
        e.preventDefault();
        make("custom");
      }
      if (e.ctrlKey && e.key.toLowerCase() === "l" && wid) {
        e.preventDefault();
        go("console");
      }
      if (
        e.key === "Escape" &&
        page === "discover" &&
        document.querySelector(".project-back")
      ) {
        document.querySelector<HTMLButtonElement>(".project-back")?.click();
        return;
      }
      if (e.key === "Escape" && page !== "play") go("play");
    }
    window.addEventListener("keydown", keys, true);
    return () => window.removeEventListener("keydown", keys, true);
  }, [page, wid]);
  return (
    <div
      className={
        "desktop " +
        (mini ? "compact " : "") +
        (page === "manage" ? "editing " : "") +
        (page === "play" && i ? "is-home" : "")
      }
    >
      <aside className="rail" aria-label={tr("main_navigation")}>
        <div className="brand" data-tauri-drag-region>
          <img src={logo} alt="" />
          <b>Lumen</b>
        </div>
        <nav>
          {pages.map(([name, I]) => (
            <button
              key={name}
              aria-current={nav === name ? "page" : undefined}
              disabled={!i && name !== "library"}
              onClick={() => go(name)}
            >
              <I />
              <span>{tr(name)}</span>
            </button>
          ))}
        </nav>
        <button
          className="add-instance"
          title={tr("create_instance_ctrl_n")}
          aria-label={tr("add_instance")}
          onClick={() => make("custom")}
        >
          <Plus />
          <span>{tr("create_new")}</span>
        </button>
        <div className="rail-bottom">
          <button onClick={() => showHelp(true)}>
            <CircleHelp />
            <span>{tr("help")}</span>
          </button>
          <small>v0.8.1</small>
        </div>
      </aside>
      <header className="top" data-tauri-drag-region>
        <Icon
          label={mini ? tr("expand_sidebar") : tr("collapse_sidebar")}
          onClick={() => {
            localStorage.mini = mini ? "no" : "yes";
            setMini(!mini);
          }}
        >
          <PanelLeft />
        </Icon>
        <span className="breadcrumb" data-tauri-drag-region>
          {tr(page as (typeof pages)[number][0])}
          {i && page !== "play" && page !== "library" && (
            <>
              <ChevronRight />
              <strong>{i.name}</strong>
            </>
          )}
        </span>
        <div
          className="flex-1 h-full"
          data-tauri-drag-region
          onDoubleClick={() => getCurrentWindow().toggleMaximize()}
        />
        <LanguagePicker disabled={!!busy} />
        {busy && <LoaderCircle className="spin" />}
        <button
          className="identity"
          title={tr("accounts")}
          onClick={() => setAccounts(true)}
        >
          <Brick type={3} />
          <span className="truncate">
            {account}
            <small>
              <i />
              {profile === -1
                ? "Microsoft"
                : lib.profiles.length
                  ? tr("offline")
                  : "Demo"}
            </small>
          </span>
          <ChevronDown />
        </button>
        <div className="controls">
          <Icon
            label={tr("minimize")}
            onClick={() => getCurrentWindow().minimize()}
          >
            <Minus />
          </Icon>
          <Icon
            label={tr("maximize_or_restore")}
            onClick={() => getCurrentWindow().toggleMaximize()}
          >
            <Square size={13} />
          </Icon>
          <Icon label={tr("close")} onClick={() => getCurrentWindow().close()}>
            <X />
          </Icon>
        </div>
      </header>
      {!ready ? (
        <div className="empty">
          <LoaderCircle className="spin" />
          {tr("opening_library")}
        </div>
      ) : (
        <Suspense fallback={<div className="empty">{tr("loading")}</div>}>
          {!i || page === "library" ? (
            <LibraryView {...tools} />
          ) : page === "play" ? (
            <Home {...tools} playButton={playButton} loaded={loaded} />
          ) : page === "manage" ? (
            <div className="studio">
              <aside>
                <button className="studio-title" onClick={() => go("play")}>
                  <Brick />
                  <span className="truncate">
                    {i.name}
                    <small>
                      {i.version} · {i.loader.split(" ")[0]}
                    </small>
                  </span>
                  <ArrowLeft />
                </button>
                <div className="studio-nav scroll">
                  {editor.map(([key, title, I], j) => (
                    <button
                      key={key}
                      className={key === tab ? "active" : ""}
                      onClick={() => setTab(key)}
                    >
                      <I />
                      {title}
                      {key === "mods" && <em>{mods.length}</em>}
                    </button>
                  ))}
                </div>
                {playButton}
              </aside>
              <main>
                <div className="subhead">
                  <h2>{editor.find(([k]) => k === tab)?.[1]}</h2>
                  <div className="flex-1" />
                  <Icon
                    label={tr("open_game_folder")}
                    onClick={() => run("folder")}
                  >
                    <FolderOpen />
                  </Icon>
                  <Icon
                    label={tr("instance_settings")}
                    onClick={() => go("settings")}
                  >
                    <SlidersHorizontal />
                  </Icon>
                </div>
                {tab === "mods" ? (
                  <ModList
                    key={wid}
                    {...shared}
                    mods={mods}
                    loaded={loaded}
                    reload={reload}
                  />
                ) : [
                    "saves",
                    "resourcepacks",
                    "shaderpacks",
                    "screenshots",
                  ].includes(tab) ? (
                  <Other key={wid + tab + rev} {...tools} page={tab} />
                ) : (
                  <Manager key={wid + tab} {...tools} tab={tab} />
                )}
              </main>
            </div>
          ) : (
            <main className="wide">
              <Other key={page + wid + rev} {...tools} page={page} />
            </main>
          )}
        </Suspense>
      )}
      {making && <NewInstance {...tools} initial={making} />}
      {stop && (
        <Modal title={tr("stop_minecraft")} close={() => confirmStop(false)}>
          <p>{tr("force_quitting_can_lose_unsaved_progress")}</p>
          <button
            onClick={async () => {
              if (await run("stop", {}, false, running)) setRunning("");
              confirmStop(false);
            }}
          >
            {tr("force_quit")}
          </button>
        </Modal>
      )}
      {help && (
        <Modal title="Lumen Launcher" close={() => showHelp(false)}>
          <div className="help-brand">
            <img src={logo} width="54" alt="" />
            <div>
              <h3>Lumen 0.8.1</h3>
              <p>Minecraft Java Edition · Windows</p>
            </div>
          </div>
          <div className="line">
            {tr("create_or_import_an_instance")}
            <kbd>Ctrl + N</kbd>
          </div>
          <div className="line">
            {tr("minecraft_log")}
            <kbd>Ctrl + L</kbd>
          </div>
          <div className="line">
            {tr("close_dialog_or_return_to_play")}
            <kbd>Esc</kbd>
          </div>
          <p>{tr("select_a_library_instance_to_pin")}</p>
          <p>{tr("turn_off_close_lumen_on_launch")}</p>
        </Modal>
      )}
      {accounts && (
        <Suspense fallback={null}>
          <Accounts
            {...shared}
            {...{ lib, mods, profile, setProfile, online, setOnline }}
            close={() => setAccounts(false)}
          />
        </Suspense>
      )}
      {options && i && (
        <Modal title={tr("launch_options")} close={() => setOptions(false)}>
          <p>
            {i.name} · {i.loader} · {i.ram} MiB
          </p>
          <label>
            {tr("server_address_optional")}
            <input
              value={server}
              onChange={(e) => setServer(e.target.value)}
              placeholder={tr("leave_blank_to_open_the_menu")}
            />
          </label>
          {closePref}
          <p>{tr("close_lumen_and_its_webview_when")}</p>
          <button className="primary" onClick={() => setOptions(false)}>
            {tr("done")}
          </button>
        </Modal>
      )}
      {toast && (
        <button role="status" className="toast" onClick={() => setToast("")}>
          {toast}
          <X />
        </button>
      )}
    </div>
  );
}
function ModList({
  i,
  mods,
  loaded,
  run,
  go,
  notify,
  busy,
  reload,
}: Screen & { mods: Mod[]; loaded: boolean; reload: () => void }) {
  const [q, setQ] = useState(""),
    [filter, setFilter] = useState("all"),
    [detail, setDetail] = useState<Mod>(),
    [toggle, setToggle] = useState<Mod>(),
    [hash, setHash] = useState(""),
    [updates, setUpdates] = useState<FileVersion[] | null>(),
    [checking, setChecking] = useState(false);
  const [scroll, setScroll] = useState(0),
    [height, setHeight] = useState(450);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = ref.current!;
    const ro = new ResizeObserver(() => setHeight(el.clientHeight));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  useEffect(() => {
    if (ref.current) ref.current.scrollTop = 0;
    setScroll(0);
  }, [q, filter]);
  const items = useMemo(
    () =>
      mods.filter(
        (m) =>
          (filter === "all" ||
            (filter === "on"
              ? m.active
              : filter === "off"
                ? !m.active
                : m.warning)) &&
          [m.title, m.file, m.id]
            .join(" ")
            .toLowerCase()
            .includes(q.trim().toLowerCase()),
      ),
    [q, filter, mods],
  );
  const start = Math.max(0, Math.floor(scroll / 62) - 3);
  async function check() {
    setChecking(true);
    try {
      setUpdates(await call<FileVersion[]>("updates", i.id));
    } catch (e) {
      notify(String(e));
    } finally {
      setChecking(false);
    }
  }
  const deps = toggle
    ? mods
        .filter((m) => m.active && m.deps.includes(toggle.id))
        .map((m) => m.title)
    : [];
  return (
    <section className="mods">
      <div className="tools">
        <label className="search">
          <Search />
          <input
            aria-label={tr("find_mods")}
            value={q}
            onChange={(e) => setQ(e.target.value)}
            placeholder={tr("search_by_mod_id_or_file")}
          />
          {q && (
            <Icon label={tr("clear_search")} onClick={() => setQ("")}>
              <X />
            </Icon>
          )}
        </label>
        <Filter value={filter} change={setFilter} />
        <div className="flex-1" />
        <Icon label={tr("rescan")} onClick={reload}>
          <RefreshCw />
        </Icon>
        <Icon
          label={tr("open_mods_folder")}
          onClick={() => run("folder", { dir: "mods" })}
        >
          <Folder />
        </Icon>
        <button onClick={() => setUpdates(null)}>
          <ArrowDownToLine />
          {tr("update")}
        </button>
        <button className="primary" onClick={() => go("discover")}>
          <Plus />
          {tr("add_mods")}
        </button>
      </div>
      <div className="modrow tableheader">
        <span>
          {tr("mod_name")} {loaded && "(" + items.length + ")"}
        </span>
        <span>{tr("version")}</span>
        <span>{tr("status")}</span>
        <span />
      </div>
      <div
        className="scroll modscroll"
        ref={ref}
        onScroll={(e) => setScroll(e.currentTarget.scrollTop)}
      >
        {!loaded ? (
          <div className="empty">{tr("reading_jar_files")}</div>
        ) : !items.length ? (
          <div className="empty">{tr("no_matching_mods")}</div>
        ) : (
          <div style={{ height: items.length * 62, position: "relative" }}>
            {items
              .slice(start, start + Math.ceil(height / 62) + 7)
              .map((m, k) => (
                <div
                  key={m.file}
                  className={"modrow entry " + (m.active ? "" : "disabled")}
                  style={{ top: (start + k) * 62 }}
                >
                  <button
                    className="modname"
                    onClick={() => {
                      setHash("");
                      setDetail(m);
                    }}
                  >
                    {m.icon ? (
                      <img src={m.icon} alt="" />
                    ) : (
                      <span className="fallback">{m.title[0]}</span>
                    )}
                    <span className="truncate">
                      {m.title}
                      <small className={m.warning ? "warn" : ""}>
                        {m.warning || m.id || m.file}
                      </small>
                    </span>
                  </button>
                  <span className="version truncate" title={m.version}>
                    {m.version || "—"}
                  </span>
                  <Switch
                    on={m.active}
                    label={m.active ? tr("enabled") : tr("disabled")}
                    onChange={() => setToggle(m)}
                  />
                  <Icon
                    label={tr("details_for") + m.title}
                    onClick={() => {
                      setHash("");
                      setDetail(m);
                    }}
                  >
                    <Ellipsis />
                  </Icon>
                </div>
              ))}
          </div>
        )}
      </div>
      {detail && (
        <Modal title={detail.title} close={() => setDetail(undefined)}>
          <p className="break-all">{detail.file}</p>
          <button
            onClick={async () => {
              try {
                const project_id = await call("identify", i.id, {
                  dir: "mods",
                  file: detail.file,
                });
                sessionStorage.lumenDetails = JSON.stringify({
                  project_id,
                  kind: 0,
                  title: detail.title,
                  dir: "mods",
                });
                go("discover");
              } catch (e) {
                notify(String(e));
              }
            }}
          >
            {tr("look_up_sha_512_on_modrinth")}
          </button>
          <p>
            {tr("direct_dependencies")}{" "}
            {detail.deps.join(", ") || tr("no_data")}
          </p>
          <button
            onClick={() =>
              call("sha", i.id, { file: detail.file })
                .then(setHash)
                .catch((e) => notify(String(e)))
            }
          >
            {tr("calculate_sha_256")}
          </button>
          {hash && <code className="break-all">{hash}</code>}
          <button
            onClick={() => run("view", { dir: "mods", file: detail.file })}
          >
            <FolderOpen />
            {tr("view_file")}
          </button>
        </Modal>
      )}
      {toggle && (
        <Modal
          title={
            (toggle.active ? tr("disable") : tr("enable")) + toggle.title + "?"
          }
          close={() => setToggle(undefined)}
        >
          <p>
            {toggle.active && deps.length
              ? tr("dependent_mods_may_stop_working") + deps.join(", ")
              : tr("changes_take_effect_next_launch")}
          </p>
          <button
            className="primary"
            disabled={busy}
            onClick={async () => {
              if (await run("toggle", { file: toggle.file }, true))
                setToggle(undefined);
            }}
          >
            {tr("confirm")}
          </button>
        </Modal>
      )}
      {updates !== undefined && (
        <Modal title={tr("update_mods")} close={() => setUpdates(undefined)}>
          {updates === null ? (
            <>
              <p>{tr("send_enabled_mod_sha_512_hashes")}</p>
              <button className="primary" disabled={checking} onClick={check}>
                {checking ? tr("checking") : tr("check")}
              </button>
            </>
          ) : updates.length ? (
            updates.map((v) => (
              <div className="line" key={v.old}>
                <span>
                  {v.old}
                  <small>{v.filename}</small>
                </span>
                <button
                  disabled={busy}
                  onClick={async () => {
                    if (await run("update", { hash: v.hashes.sha512 }, true))
                      setUpdates(undefined);
                  }}
                >
                  {tr("install")}
                </button>
              </div>
            ))
          ) : (
            <p>{tr("no_other_versions_found")}</p>
          )}
        </Modal>
      )}
    </section>
  );
}
createRoot(document.getElementById("root")!).render(
  <TooltipProvider delayDuration={480}>
    <App />
  </TooltipProvider>,
);
