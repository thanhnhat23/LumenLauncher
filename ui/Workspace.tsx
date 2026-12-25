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
  ["version", "Phiên bản", Component],
  ["mods", "Mod", Box],
  ["resourcepacks", "Gói tài nguyên", Layers],
  ["shaderpacks", "Shader", Sun],
  ["saves", "Thế giới", Globe2],
  ["servers", "Máy chủ", Server],
  ["screenshots", "Ảnh chụp", Images],
  ["notes", "Ghi chú", NotebookPen],
  ["console", "Nhật ký Minecraft", Terminal],
  ["history", "Log khác", ScrollText],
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
    const key = i.group || "Chưa phân nhóm";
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
    ["mods", "Mod", Box, p.loaded ? active.length : null, "Đang bật"],
    ["resourcepacks", "Gói tài nguyên", Layers, info?.packs, "Trong thư mục"],
    [
      "shaderpacks",
      "Shader",
      Sun,
      info?.shaders,
      info?.iris?.active ? "Iris đang bật" : "Trong thư mục",
    ],
    ["screenshots", "Ảnh chụp", Images, info?.shots, "Ảnh đã lưu"],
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
              Quản lý
            </button>
            <Icon label="Thư mục game" onClick={() => run("folder")}>
              <FolderOpen />
            </Icon>
          </div>
        </div>
        <div className="sky-meta">
          <span>Chơi lần cuối</span>
          {dateLabel(i.last)}
        </div>
      </section>
      <div className="deck">
        <div className="collection">
          <div className="section-title">
            <h2>Nội dung của bạn</h2>
            <button className="text-link" onClick={() => go("Khám phá")}>
              <Plus />
              Thêm nội dung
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
            <h2>Thế giới gần đây</h2>
            <button className="text-link" onClick={() => go("saves")}>
              Xem tất cả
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
                  {info ? "Chưa có thế giới" : "Đang đọc thế giới…"}
                  <small>Mở thư mục lưu game</small>
                </span>
                <ChevronRight />
              </button>
            )}
          </div>
          <div className="section-title shortcuts">
            <h2>Truy cập nhanh</h2>
          </div>
          <div className="quick">
            {[editor[5], editor[8], editor[7]].map(([id, title, I]) => (
              <button key={id} onClick={() => go(id)}>
                <I />
                {id === "console" ? "Nhật ký" : title}
              </button>
            ))}
          </div>
        </div>
      </div>
      {switching && (
        <Modal title="Chọn instance" close={() => show(false)}>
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
            Tạo instance
          </button>
        </Modal>
      )}
      {world && (
        <Modal title={world} close={() => setWorld("")}>
          <p>
            {i.name} · {i.loader}. Vào thẳng thế giới cần Minecraft hỗ trợ Quick
            Play.
          </p>
          <button onClick={() => run("world", { file: world })}>
            <Archive />
            Sao lưu ZIP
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
            Vào thế giới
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
            Thư viện <em>{lib.instances.length}</em>
          </h2>
          <div className="flex gap-2">
            <button onClick={() => make("import")}>
              <FolderInput />
              Nhập gói
            </button>
            <button className="primary" onClick={() => make("custom")}>
              <Plus />
              Tạo instance
            </button>
          </div>
        </div>
        <div className="line">
          <label className="search flex-1">
            <Search />
            <input
              placeholder="Tìm theo tên, nhóm, phiên bản hoặc loader"
              value={q}
              onChange={(e) => search(e.target.value)}
            />
          </label>
          <Icon
            label={grid ? "Dạng danh sách" : "Dạng lưới"}
            onClick={() => {
              localStorage.shelf = grid ? "list" : "grid";
              layout(!grid);
            }}
          >
            {grid ? <List /> : <Grid2X2 />}
          </Icon>
          <Icon label="Thư mục instance" onClick={() => run("instancesFolder")}>
            <FolderOpen />
          </Icon>
          <Icon label="Quét thư viện" onClick={reload}>
            <RefreshCw />
          </Icon>
        </div>
        {!all.length && (
          <p>
            {q
              ? "Không tìm thấy instance."
              : "Tạo mới hoặc nhập gói để bắt đầu."}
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
                      open("Tác vụ");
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
        {!!lib.archived.length && <h3>Đã lưu trữ</h3>}
        {lib.archived.map((v) => (
          <div className="line" key={v}>
            {v}
            <button onClick={() => run("restore", { file: v }, true)}>
              Khôi phục
            </button>
          </div>
        ))}
        <div className="library-footer">
          <button className="text-link" onClick={() => run("vault")}>
            <Archive />
            Bản sao lưu
          </button>
          <span>
            Tổng thời gian ·{" "}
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
            Chơi
          </button>
          <button onClick={() => pick(p, x)}>
            <SlidersHorizontal />
            Quản lý instance
          </button>
          <button onClick={() => choose(x.id)}>
            <ArrowUpRight />
            Trang chơi
          </button>
          <button onClick={() => run("folder", {}, false, x.id)}>
            <FolderOpen />
            Thư mục
          </button>
          <button onClick={() => store("pin", !x.pin)}>
            <Pin />
            {x.pin ? "Bỏ ghim" : "Ghim lên đầu"}
          </button>
          <button
            onClick={() => {
              setGroup(x.group || "");
              open("Đổi nhóm");
            }}
          >
            <Layers />
            Đổi nhóm
          </button>
          <button
            onClick={() => {
              setGroup(x.name);
              open("Đổi tên");
            }}
          >
            <Pencil />
            Đổi tên
          </button>
          {x.source && (
            <button onClick={() => make("source:" + x.id)}>
              <Download />
              Phiên bản modpack
            </button>
          )}
          <button onClick={() => run("shortcut", {}, false, x.id)}>
            <SquareArrowOutUpRight />
            Tạo lối tắt offline
          </button>
          <button onClick={() => run("duplicate", {}, true, x.id)}>
            <Copy />
            Sao chép
          </button>
          <button
            title="Sao chép cấu hình và mod, bỏ qua thế giới và ảnh chụp"
            disabled={busy}
            onClick={() => run("template", {}, true, x.id)}
          >
            <Layers />
            Tạo từ mẫu này
          </button>
          <button onClick={() => run("export", {}, false, x.id)}>
            <Download />
            Xuất ZIP
          </button>
          <button onClick={() => open("Lưu trữ instance")}>
            <Archive />
            Lưu trữ
          </button>
        </aside>
      )}
      {modal && x && (
        <Modal title={modal + " · " + x.name} close={() => open("")}>
          {modal === "Đổi tên" ? (
            <>
              <label>
                Tên hiển thị trong Lumen
                <input
                  maxLength={60}
                  autoFocus
                  value={group}
                  onChange={(e) => setGroup(e.target.value)}
                />
              </label>
              <p>Để trống để dùng tên gốc của instance. Thư mục giữ nguyên.</p>
              <button
                className="primary"
                onClick={() => store("alias", group.trim())}
              >
                Lưu
              </button>
            </>
          ) : modal === "Đổi nhóm" ? (
            <>
              <label>
                Nhóm
                <input
                  autoFocus
                  value={group}
                  onChange={(e) => setGroup(e.target.value)}
                  placeholder="Để trống để bỏ nhóm"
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
                Lưu
              </button>
            </>
          ) : modal === "Tác vụ" ? (
            <>
              <button onClick={() => pick(p, x)}>Quản lý</button>
              <button onClick={() => run("folder", {}, false, x.id)}>
                Thư mục
              </button>
              <button
                onClick={() => {
                  setGroup(x.group || "");
                  open("Đổi nhóm");
                }}
              >
                Đổi nhóm
              </button>
              <button onClick={() => store("pin", !x.pin)}>
                {x.pin ? "Bỏ ghim" : "Ghim"}
              </button>
            </>
          ) : (
            <>
              <p>
                Di chuyển khỏi thư viện dùng chung. Bạn có thể khôi phục lại ở
                cuối danh sách.
              </p>
              <button
                disabled={busy}
                onClick={async () => {
                  if (await run("archive", {}, true, x.id)) open("");
                }}
              >
                Lưu trữ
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
      title="Tạo instance"
      close={() => {
        if (!installing) close();
        else p.notify("Hãy hủy tải trước khi đóng.");
      }}
    >
      <div className="creator">
        <div className="create-menu" inert={installing}>
          <button
            aria-pressed={mode === "custom"}
            onClick={() => set("custom")}
          >
            <Component />
            Tùy chỉnh
          </button>
          <button
            aria-pressed={mode === "import"}
            onClick={() => set("import")}
          >
            <FolderInput />
            Nhập gói
          </button>
          <small>Kho modpack</small>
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
                      ? "Tải gói .mrpack hoặc chọn trực tiếp trong Khám phá."
                      : "Mở danh mục của nhà cung cấp. Để nhập vào Lumen, dùng bản xuất ZIP theo định dạng Prism hoặc MRPACK."}
                  </p>
                  <div className="flex gap-2">
                    <button onClick={() => p.run("providers", { site: mode })}>
                      Mở {mode}
                      <ExternalLink />
                    </button>
                    {p.i && ["Modrinth", "CurseForge"].includes(mode) && (
                      <button
                        onClick={() => {
                          sessionStorage.discovery = mode;
                          p.go("Khám phá");
                          close();
                        }}
                      >
                        Khám phá modpack
                      </button>
                    )}
                  </div>
                </>
              )}
              <label>
                Gói ZIP Prism hoặc MRPACK
                <input
                  placeholder="Đường dẫn tới tệp"
                  value={file}
                  onChange={(e) => change(e.target.value)}
                />
              </label>
              <div className="line">
                <button onClick={choose}>
                  <FolderOpen />
                  Chọn tệp
                </button>
                <button
                  className="primary"
                  disabled={!file.trim() || p.busy}
                  onClick={async () => {
                    if (await p.run("import", { file, group }, true)) close();
                  }}
                >
                  Nhập vào thư viện
                </button>
              </div>
              <p>
                Chỉ nhập gói từ nguồn tin cậy. Không nhập trực tiếp định dạng
                ZIP riêng của CurseForge. Chọn kho bên trái để cài trực tiếp từ
                FTB, ATLauncher hoặc Technic.
              </p>
            </>
          )}
          <label className="group-entry">
            Nhóm
            <input
              disabled={installing}
              maxLength={48}
              value={group}
              placeholder="Chưa phân nhóm"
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
          title="Chia sẻ nhật ký"
          close={() => {
            if (!sending) review(undefined);
          }}
        >
          {link ? (
            <>
              <p>Liên kết đã tạo</p>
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
                    notify("Đã sao chép liên kết");
                  } catch {
                    notify("Chọn liên kết để sao chép");
                  }
                }}
              >
                Sao chép liên kết
              </button>
            </>
          ) : (
            <>
              <p>
                Chỉ nội dung dưới đây sẽ được gửi tới mclo.gs. Bất kỳ ai có liên
                kết đều có thể đọc. Xóa tên, IP và dữ liệu riêng tư trước khi
                gửi.
              </p>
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
                {sending ? "Đang tải…" : "Gửi nội dung này đến mclo.gs"}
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
          label="Thư mục log"
          onClick={() =>
            run(selected === "Lumen" ? "folder" : "logFolder", { dir: "logs" })
          }
        >
          <FolderOpen />
        </Icon>
      </div>
      <div className="line logtools">
        <Switch label="Theo dõi" on={live} onChange={() => follow(!live)} />
        <Switch label="Ngắt dòng" on={wrap} onChange={() => toggle(!wrap)} />
        <div className="flex-1" />
        <Icon
          label="Sao chép phần đang xem"
          onClick={async () => {
            try {
              await navigator.clipboard.writeText(lines.join("\n"));
              notify("Đã sao chép");
            } catch {
              notify("Không truy cập được clipboard");
            }
          }}
        >
          <Copy />
        </Icon>
        <Icon
          label="Xem trước khi chia sẻ"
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
          label="Làm trống màn hình"
          onClick={() => clear(start ? "" : text)}
        >
          {start ? <History /> : <Trash2 />}
        </Icon>
        <Icon
          label="Xuống cuối"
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
              ? "Chưa có dòng phù hợp."
              : "Chưa có tệp log."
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
            aria-label="Lọc nhật ký"
            placeholder="Tìm trong nhật ký"
            type="search"
            value={q}
            onChange={(e) => search(e.target.value)}
          />
        </label>
        <button onClick={() => level(filter === "all" ? "issues" : "all")}>
          {filter === "all" ? "Chỉ lỗi và cảnh báo" : "Tất cả"}
        </button>
        <small>{lines.length} dòng cuối</small>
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
        notify("Đã lưu ghi chú");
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
          aria-label="Ghi chú"
          disabled={!ready}
          maxLength={15000}
          value={notes}
          onChange={(e) => {
            change(e.target.value);
            localStorage[draft] = e.target.value;
          }}
          placeholder="Ghi lại cấu hình, tọa độ hoặc các thay đổi cho instance này…"
        />
        <div className="line">
          <small>
            {notes === base ? "Đã lưu" : "Bản nháp trên máy"} · {notes.length}{" "}
            ký tự
          </small>
          <button
            disabled={!ready || base === notes}
            className="primary"
            onClick={() => store("notes", notes)}
          >
            Lưu ghi chú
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
            aria-label="Tên máy chủ"
            placeholder="Tên máy chủ"
            value={name}
            onChange={(e) => rename(e.target.value)}
          />
          <input
            className="flex-1"
            placeholder="Địa chỉ hoặc host:port"
            aria-label="Địa chỉ máy chủ"
            value={ip}
            onChange={(e) => address(e.target.value)}
          />
          <button className="primary" disabled={!ready || !ip.trim()}>
            Lưu
          </button>
        </form>
        {[[saved, "Lumen"], [recent, "Minecraft · servers.dat"] as const].map(
          ([_, key], index) => {
            const list = index ? recent : saved;
            return (
              <div key={String(key)}>
                <h3>{String(key)}</h3>
                {!list.length && <p>Chưa có máy chủ.</p>}
                {list.map((v, k) => (
                  <div className="line panel" key={k}>
                    <Server />
                    <span className="truncate flex-1">
                      {v.name}
                      <small>{v.ip}</small>
                    </span>
                    {!index && (
                      <Icon
                        label="Xóa khỏi Lumen"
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
                      Kết nối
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
        <Modal title="Chọn phiên bản" close={() => versionDialog("")}>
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
              ? "Khôi phục phiên bản trước?"
              : "Đổi phiên bản cho " + i.name + "?"
          }
          close={() => versionDialog("")}
        >
          {versionMode === "confirm" && (
            <strong>
              {String(request?.version)} · {String(request?.loader)}{" "}
              {String(request?.build)}
            </strong>
          )}
          <p>
            Lumen sao lưu cấu hình phiên bản hiện tại trước khi đổi. Mod và
            world giữ nguyên. Sao lưu world trước khi đổi bản game, đặc biệt khi
            hạ phiên bản.
          </p>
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
            Xác nhận
          </button>
        </Modal>
      )}
      <div className="line">
        <h3>
          {i.name} · {i.loader}
        </h3>
        <button onClick={() => run("check")} disabled={busy}>
          Kiểm tra thư viện
        </button>
      </div>
      <div className="line">
        <button onClick={() => versionDialog("change")}>
          <Component />
          Đổi phiên bản / loader
        </button>
        <button onClick={() => versionDialog("restore")}>
          <History />
          Khôi phục phiên bản
        </button>
      </div>
      {info?.components?.map((c, k) => (
        <div className="line panel" key={k}>
          <Component />
          <span className="flex-1">{c.id}</span>
          <code>{c.version || "Tự động"}</code>
        </div>
      ))}
      <div className="panel">
        <h3>Java · {i.ram} MiB</h3>
        <code>
          {i.autoJava
            ? "Tự chọn Java theo phiên bản Minecraft"
            : i.java || "Chưa thiết lập"}
        </code>
        <div className="line">
          <button onClick={() => go("Cài đặt")}>Đổi Java và RAM</button>
          <button onClick={() => p.make("custom")}>Tạo bản khác</button>
        </div>
      </div>
    </div>
  );
}
