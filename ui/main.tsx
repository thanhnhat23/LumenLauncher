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
  ["Chơi", Gamepad2],
  ["Thư viện", LibraryBig],
  ["Quản lý", Boxes],
  ["Khám phá", Compass],
  ["Hiệu năng", Gauge],
  ["Cài đặt", Settings2],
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
    [page, setPage] = useState("Chơi"),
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
      notify("Lỗi · " + String(e));
      return false;
    } finally {
      lock.current = false;
      setBusy("");
    }
  };
  function go(name: string) {
    setOptions(false);
    if (editor.some(([v]) => v === name)) {
      setPage("Quản lý");
      setTab(name);
    } else setPage(name);
  }
  function choose(instance: string) {
    setServer("");
    setId(instance);
    go("Chơi");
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
      label="Đóng Lumen khi chơi"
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
  const nav = page === "Cài đặt" ? "Cài đặt" : page;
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
          ? "Đang mở…"
          : running
            ? "Dừng game"
            : profile === -1 || lib.profiles.length
              ? "Chơi ngay"
              : "Chơi demo"}
      </button>
      <Icon label="Tùy chọn khởi chạy" onClick={() => setOptions(true)}>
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
        page === "Khám phá" &&
        document.querySelector(".project-back")
      ) {
        document.querySelector<HTMLButtonElement>(".project-back")?.click();
        return;
      }
      if (e.key === "Escape" && page !== "Chơi") go("Chơi");
    }
    window.addEventListener("keydown", keys, true);
    return () => window.removeEventListener("keydown", keys, true);
  }, [page, wid]);
  return (
    <div
      className={
        "desktop " +
        (mini ? "compact " : "") +
        (page === "Quản lý" ? "editing " : "") +
        (page === "Chơi" && i ? "is-home" : "")
      }
    >
      <aside className="rail" aria-label="Điều hướng chính">
        <div className="brand" data-tauri-drag-region>
          <img src={logo} alt="" />
          <b>Lumen</b>
        </div>
        <nav>
          {pages.map(([name, I]) => (
            <button
              key={name}
              aria-current={nav === name ? "page" : undefined}
              disabled={!i && name !== "Thư viện"}
              onClick={() => go(name)}
            >
              <I />
              <span>{name}</span>
            </button>
          ))}
        </nav>
        <button
          className="add-instance"
          title="Tạo instance · Ctrl + N"
          aria-label="Thêm instance"
          onClick={() => make("custom")}
        >
          <Plus />
          <span>Tạo mới</span>
        </button>
        <div className="rail-bottom">
          <button onClick={() => showHelp(true)}>
            <CircleHelp />
            <span>Trợ giúp</span>
          </button>
          <small>v0.8.1</small>
        </div>
      </aside>
      <header className="top" data-tauri-drag-region>
        <Icon
          label={mini ? "Mở rộng thanh bên" : "Thu gọn thanh bên"}
          onClick={() => {
            localStorage.mini = mini ? "no" : "yes";
            setMini(!mini);
          }}
        >
          <PanelLeft />
        </Icon>
        <span className="breadcrumb" data-tauri-drag-region>
          {page}
          {i && page !== "Chơi" && page !== "Thư viện" && (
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
        {busy && <LoaderCircle className="spin" />}
        <button
          className="identity"
          title="Tài khoản"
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
                  ? "Offline"
                  : "Demo"}
            </small>
          </span>
          <ChevronDown />
        </button>
        <div className="controls">
          <Icon label="Thu nhỏ" onClick={() => getCurrentWindow().minimize()}>
            <Minus />
          </Icon>
          <Icon
            label="Phóng to hoặc khôi phục"
            onClick={() => getCurrentWindow().toggleMaximize()}
          >
            <Square size={13} />
          </Icon>
          <Icon label="Đóng" onClick={() => getCurrentWindow().close()}>
            <X />
          </Icon>
        </div>
      </header>
      {!ready ? (
        <div className="empty">
          <LoaderCircle className="spin" />
          Đang mở thư viện
        </div>
      ) : (
        <Suspense fallback={<div className="empty">Đang tải…</div>}>
          {!i || page === "Thư viện" ? (
            <LibraryView {...tools} />
          ) : page === "Chơi" ? (
            <Home {...tools} playButton={playButton} loaded={loaded} />
          ) : page === "Quản lý" ? (
            <div className="studio">
              <aside>
                <button className="studio-title" onClick={() => go("Chơi")}>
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
                  <Icon label="Mở thư mục game" onClick={() => run("folder")}>
                    <FolderOpen />
                  </Icon>
                  <Icon label="Cài đặt instance" onClick={() => go("Cài đặt")}>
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
        <Modal title="Dừng Minecraft?" close={() => confirmStop(false)}>
          <p>
            Buộc đóng game có thể mất tiến trình chưa lưu. Nếu có thể, hãy thoát
            từ menu Minecraft.
          </p>
          <button
            onClick={async () => {
              if (await run("stop", {}, false, running)) setRunning("");
              confirmStop(false);
            }}
          >
            Buộc dừng
          </button>
        </Modal>
      )}
      {help && (
        <Modal title="Lumen Launcher" close={() => showHelp(false)}>
          <div className="help-brand">
            <img src={logo} width="54" alt="" />
            <div>
              <h3>Lumen 0.7</h3>
              <p>Minecraft Java Edition · Windows</p>
            </div>
          </div>
          <div className="line">
            Tạo hoặc nhập instance<kbd>Ctrl + N</kbd>
          </div>
          <div className="line">
            Nhật ký Minecraft<kbd>Ctrl + L</kbd>
          </div>
          <div className="line">
            Đóng hộp thoại hoặc về trang Chơi<kbd>Esc</kbd>
          </div>
          <p>
            Chọn instance trong Thư viện để ghim, đổi nhóm, sao chép và xuất
            ZIP. Bấm chuột phải để mở tác vụ nhanh.
          </p>
          <p>
            Để xem log và dừng game từ Lumen, tắt “Đóng Lumen khi chơi” trong
            tùy chọn khởi chạy.
          </p>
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
        <Modal title="Tùy chọn khởi chạy" close={() => setOptions(false)}>
          <p>
            {i.name} · {i.loader} · {i.ram} MiB
          </p>
          <label>
            Địa chỉ máy chủ (tùy chọn)
            <input
              value={server}
              onChange={(e) => setServer(e.target.value)}
              placeholder="Để trống để vào menu"
            />
          </label>
          {closePref}
          <p>
            Đóng cả giao diện và WebView sau khi Java khởi động. Khi tắt tùy
            chọn này, bạn có thể xem nhật ký trực tiếp trong Quản lý.
          </p>
          <button className="primary" onClick={() => setOptions(false)}>
            Xong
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
            aria-label="Tìm mod"
            value={q}
            onChange={(e) => setQ(e.target.value)}
            placeholder="Tìm mod, ID hoặc tên tệp"
          />
          {q && (
            <Icon label="Xóa tìm kiếm" onClick={() => setQ("")}>
              <X />
            </Icon>
          )}
        </label>
        <Filter value={filter} change={setFilter} />
        <div className="flex-1" />
        <Icon label="Quét lại" onClick={reload}>
          <RefreshCw />
        </Icon>
        <Icon
          label="Mở thư mục mod"
          onClick={() => run("folder", { dir: "mods" })}
        >
          <Folder />
        </Icon>
        <button onClick={() => setUpdates(null)}>
          <ArrowDownToLine />
          Cập nhật
        </button>
        <button className="primary" onClick={() => go("Khám phá")}>
          <Plus />
          Thêm mod
        </button>
      </div>
      <div className="modrow tableheader">
        <span>Tên mod {loaded && "(" + items.length + ")"}</span>
        <span>Phiên bản</span>
        <span>Trạng thái</span>
        <span />
      </div>
      <div
        className="scroll modscroll"
        ref={ref}
        onScroll={(e) => setScroll(e.currentTarget.scrollTop)}
      >
        {!loaded ? (
          <div className="empty">Đang đọc các tệp JAR…</div>
        ) : !items.length ? (
          <div className="empty">Không có mod phù hợp.</div>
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
                    label={m.active ? "Đang bật" : "Đã tắt"}
                    onChange={() => setToggle(m)}
                  />
                  <Icon
                    label={"Chi tiết " + m.title}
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
                go("Khám phá");
              } catch (e) {
                notify(String(e));
              }
            }}
          >
            Tra cứu trên Modrinth bằng SHA-512
          </button>
          <p>
            Phụ thuộc trực tiếp · {detail.deps.join(", ") || "Chưa có dữ liệu"}
          </p>
          <button
            onClick={() =>
              call("sha", i.id, { file: detail.file })
                .then(setHash)
                .catch((e) => notify(String(e)))
            }
          >
            Tính SHA-256
          </button>
          {hash && <code className="break-all">{hash}</code>}
          <button
            onClick={() => run("view", { dir: "mods", file: detail.file })}
          >
            <FolderOpen />
            Xem tệp
          </button>
        </Modal>
      )}
      {toggle && (
        <Modal
          title={(toggle.active ? "Tắt " : "Bật ") + toggle.title + "?"}
          close={() => setToggle(undefined)}
        >
          <p>
            {toggle.active && deps.length
              ? "Mod phụ thuộc có thể ngừng hoạt động: " + deps.join(", ")
              : "Thay đổi áp dụng cho lần mở game tiếp theo."}
          </p>
          <button
            className="primary"
            disabled={busy}
            onClick={async () => {
              if (await run("toggle", { file: toggle.file }, true))
                setToggle(undefined);
            }}
          >
            Xác nhận
          </button>
        </Modal>
      )}
      {updates !== undefined && (
        <Modal title="Cập nhật mod" close={() => setUpdates(undefined)}>
          {updates === null ? (
            <>
              <p>
                Gửi SHA-512 các mod đang bật, loader và phiên bản Minecraft tới
                Modrinth. Bạn sẽ chọn từng bản để cài.
              </p>
              <button className="primary" disabled={checking} onClick={check}>
                {checking ? "Đang kiểm tra…" : "Kiểm tra"}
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
                  Cài
                </button>
              </div>
            ))
          ) : (
            <p>Không tìm thấy phiên bản khác.</p>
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
