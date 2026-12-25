import { HistoryGC, MemoryOptions } from "./Memory";
import { ProjectPage } from "./Project";
import { Create } from "./Create";
import { useEffect, useState, useRef, type ReactNode } from "react";
import {
  Plus,
  FolderOpen,
  ArchiveRestore,
  ArrowDownToLine,
  Copy,
  Play,
  Archive,
  Settings2,
  RefreshCw,
  ChevronLeft,
  Search,
  ExternalLink,
  Folder,
  File,
  Image,
  SlidersHorizontal,
  HardDrive,
  Monitor,
  Activity,
  Clock3,
} from "lucide-react";
import { call, hours, type Mod, type Library, type Screen } from "./api";
import { Modal, Icon, Switch } from "./shared";
import { Scenery } from "./Scenery";
type Props = Screen & {
  page: string;
  lib: Library;
  mods: Mod[];
  choose: (id: string) => void;
  play: import("./api").Launch;
  reload: () => void;
  profile: number;
  setProfile: (v: number) => void;
  closePref: ReactNode;
  openAccount: () => void;
};
type Item = { name: string; folder: boolean; world: boolean };
type Project = {
  project_id: string;
  title: string;
  description: string;
  author: string;
  downloads: number;
  icon_url?: string;
  gallery?: string[];
  featured_gallery?: string;
};
type Perf = {
  iris?: { active: boolean | null; pack: string | null };
  profiles: string[][];
  current: string[];
  stats: string;
};
const titles: Record<string, string> = {
  saves: "Thế giới",
  resourcepacks: "Gói tài nguyên",
  shaderpacks: "Shader",
  screenshots: "Ảnh chụp",
};
const imgAllowed = (s?: string): s is string =>
  !!s &&
  /^https:\/\/(cdn\.modrinth\.com|(?:media|mediafilez|edge)\.forgecdn\.net)\//.test(
    s,
  );
const cache = new Map<string, { time: number; hits: Project[] }>();
function Preview({ p }: { p: Project }) {
  const photo = [p.featured_gallery, ...(p.gallery ?? [])].find(imgAllowed);
  const [failed, fail] = useState(false);
  if (failed || (!photo && !imgAllowed(p.icon_url)))
    return <div className="cover fallback">{p.title[0]}</div>;
  return (
    <div className={"cover " + (photo ? "photo" : "")}>
      <img
        loading="lazy"
        decoding="async"
        src={photo || p.icon_url}
        onError={() => fail(true)}
        referrerPolicy="no-referrer"
        alt=""
      />
      {photo && imgAllowed(p.icon_url) && (
        <img
          className="badge"
          src={p.icon_url}
          loading="lazy"
          alt=""
          referrerPolicy="no-referrer"
          onError={(e) => (e.currentTarget.hidden = true)}
        />
      )}
    </div>
  );
}
function Browser({ i, run, notify, busy, go }: Props) {
  const [local] = useState<{
    kind: number;
    project_id: string;
    title: string;
    dir: string;
  } | null>(() => JSON.parse(sessionStorage.getItem("lumenDetails") || "null"));
  const pos = useRef(0);
  useEffect(() => {
    sessionStorage.removeItem("lumenDetails");
  }, []);
  const [source, change] = useState(
      !local && sessionStorage.discovery === "CurseForge"
        ? "curse"
        : "modrinth",
    ),
    [key, ready] = useState(false);
  useEffect(() => {
    sessionStorage.removeItem("discovery");
    call<boolean>("cfReady")
      .then(ready)
      .catch(() => {});
  }, []);
  const cf = source === "curse",
    label = cf ? "CurseForge" : "Modrinth";
  const web = (project: string) =>
    cf ? run("browser", { site: "cfid", project }) : run("web", { project });

  const [kind, setKind] = useState(
      local?.kind ?? (sessionStorage.discovery ? 1 : 0),
    ),
    [q, setQ] = useState(""),
    [hits, setHits] = useState<Project[]>(),
    [selected, setSelected] = useState<Project | undefined>(
      local
        ? { ...local, author: "", downloads: 0, description: "" }
        : undefined,
    ),
    [loading, setLoading] = useState(false);
  const kinds = ["Mod", "Modpack", "Gói tài nguyên", "Shader"];
  const [error, report] = useState(""),
    [revision, refresh] = useState(0);
  const blocked = cf && !key;
  const query = q.trim();
  useEffect(() => {
    if (selected || blocked) {
      setLoading(false);
      return;
    }
    const k = JSON.stringify([source, i.id, i.version, i.loader, kind, query]);
    let live = true;
    report("");
    const prev = cache.get(k);
    if (!selected && prev && Date.now() - prev.time < 180000) {
      setHits(prev.hits);
      setLoading(false);
      return;
    }
    setLoading(true);
    const t = setTimeout(
      async () => {
        try {
          {
            const rows = await call<Project[]>("search", i.id, {
              kind,
              source,
              query,
            });
            if (live) {
              setHits(rows);
              if (cache.size >= 12) cache.delete(cache.keys().next().value!);
              cache.set(k, { time: Date.now(), hits: rows });
            }
          }
        } catch (e) {
          if (live) report(String(e));
        } finally {
          if (live) setLoading(false);
        }
      },
      selected || !query ? 0 : 350,
    );
    return () => {
      live = false;
      clearTimeout(t);
    };
  }, [
    source,
    i.id,
    i.version,
    i.loader,
    kind,
    query,
    blocked,
    selected,
    revision,
  ]);
  function openProject(p: Project) {
    pos.current = document.querySelector(".pages")?.scrollTop || 0;
    document.querySelector(".pages")?.scrollTo(0, 0);
    setSelected(p);
  }
  if (selected)
    return (
      <ProjectPage
        i={i}
        card={selected}
        kind={kind}
        source={source}
        web={web}
        run={run}
        busy={busy}
        back={() => {
          if (local) {
            go(local.dir);
            return;
          }
          setSelected(undefined);
          requestAnimationFrame(() => {
            document.querySelector(".pages")?.scrollTo(0, pos.current);
          });
        }}
      />
    );
  return (
    <>
      <div className="line">
        <h2>Khám phá</h2>
        <p>
          {i.name} · Minecraft {i.version} · {i.loader}
        </p>
      </div>
      <div className="line">
        <div className="segments">
          {["Modrinth", "CurseForge"].map((v, k) => (
            <button
              key={v}

              aria-pressed={label === v}
              onClick={() => {
                if (label === v && !selected) return;
                change(k ? "curse" : "modrinth");
                setSelected(undefined);
                setHits(undefined);
              }}
            >
              {v}
            </button>
          ))}
        </div>
        <div className="flex gap-2">
          {cf && (
            <button onClick={() => run("browser", { site: "curse", kind })}>
              Mở CurseForge
              <ExternalLink />
            </button>
          )}
          {kind !== 1 && (
            <button
              disabled={busy}
              onClick={() => run("local", { kind }, true)}
            >
              <FolderOpen />
              Thêm từ máy
            </button>
          )}
        </div>
      </div>
      <div className="tabs">
        {kinds.map((s, k) => (
          <button
            key={s}
            className={kind === k ? "current" : ""}

            onClick={() => {
              if (k === kind && !selected) return;
              setKind(k);
              setHits(undefined);
              setSelected(undefined);
            }}
          >
            {s}
          </button>
        ))}
      </div>
      {cf && !key ? (
        <section className="panel">
          <h3>
            {kind === 1 ? "Modpack CurseForge" : "Tải qua trang CurseForge"}
          </h3>
          <p>
            {kind === 1
              ? "Gói CurseForge ZIP cần trình cài của nhà cung cấp. Lumen nhập được MRPACK và ZIP Prism ở Thư viện."
              : "Mở CurseForge, chọn đúng phiên bản Minecraft và loader, sau đó dùng Thêm từ máy để chọn tệp đã tải. Để tìm và cài trực tiếp, cấu hình LUMEN_CURSEFORGE_API_KEY rồi mở lại Lumen."}
          </p>
        </section>
      ) : (
        <>
          {!selected && (
            <div className="line">
              <label className="search flex-1">
                <Search />
                <input
                  type="search"
                  aria-label="Tìm nội dung"
                  value={q}
                  placeholder={
                    "Tìm " + kinds[kind].toLowerCase() + " trên " + label
                  }
                  onChange={(e) => setQ(e.target.value)}
                />
              </label>
              <small>
                {query ? "Kết quả tìm kiếm" : "Phổ biến"} · {i.version}
              </small>
            </div>
          )}
          {error ? (
            <div role="alert" className="line">
              <p>{error}</p>
              <button
                onClick={() => {
                  if (selected) setSelected(undefined);
                  else refresh((v) => v + 1);
                }}
              >
                {selected ? "Trở lại" : "Thử lại"}
              </button>
            </div>
          ) : loading ? (
            <p>Đang tải từ {label}…</p>
          ) : (
            <>
              {hits?.length === 0 && (
                <p>Không có kết quả phù hợp với bản game và loader đã chọn.</p>
              )}
              <div className="catalog-grid">
                {hits?.map((p) => (
                  <article
                    className="project catalog-result"
                    key={source + p.project_id}
                  >
                    <div className="catalog-name">
                      <Preview p={p} />
                      <div>
                        <h3>
                          <button
                            className="project-title"
                            onClick={() => openProject(p)}
                          >
                            {p.title}
                          </button>
                        </h3>
                        <small>{p.author}</small>
                      </div>
                    </div>
                    <p>{p.description}</p>
                    <div className="catalog-actions">
                      <small>
                        {(p.downloads ?? 0).toLocaleString("vi")} lượt tải
                      </small>
                      <Icon
                        label={"Xem trên " + label}
                        onClick={() => web(p.project_id)}
                      >
                        <ExternalLink />
                      </Icon>
                      <button onClick={() => openProject(p)}>
                        Xem chi tiết
                      </button>
                    </div>
                  </article>
                ))}
              </div>
            </>
          )}
        </>
      )}
    </>
  );
}
function Tuning({ i, go, run, mods, notify, closePref, busy }: Props) {
  const [perf, setPerf] = useState<Perf>(),
    [choice, setChoice] = useState<number>();
  useEffect(() => {
    call<Perf>("performance", i.id)
      .then(setPerf)
      .catch((e) => notify(String(e)));
  }, [i.id]);
  const names = ["Cân bằng", "Nhẹ", "Hoàn tác"];
  const fmt = (v: string, n: number) =>
    !v
      ? "—"
      : n === 3
        ? v === "true"
          ? "Bật"
          : "Tắt"
        : n === 4
          ? (["Tất cả", "Giảm", "Ít nhất"][+v] ?? v)
          : v;
  return (
    <>
      <h2>Hiệu năng</h2>
      <HistoryGC i={i} run={run} go={go} busy={busy} />
      <div className="panel">
        {closePref}
        <p>
          Giải phóng giao diện WebView2 và tiến trình Lumen sau khi Java khởi
          chạy. Tắt nếu muốn theo dõi console.
        </p>
      </div>
      <div className="panel">
        {typeof perf?.iris?.active === "boolean" && (
          <div className="line">
            <div>
              <h3>
                Iris · {perf.iris.active ? "Đang bật shader" : "Đã tắt shader"}
              </h3>
              <p>
                {perf.iris.pack || "Chưa chọn gói"} · Giữ gói đã chọn khi tắt.
              </p>
            </div>
            <button
              disabled={busy}
              onClick={() => run("iris", { enabled: !perf.iris?.active }, true)}
            >
              {perf.iris.active ? "Tắt shader" : "Bật shader"}
            </button>
          </div>
        )}
        <h3>Đồ họa và mô phỏng</h3>
        <p>
          Tầm nhìn ngắn hơn giúp giảm số chunk cần dựng. Khoảng mô phỏng thấp có
          thể ảnh hưởng trang trại trong world đơn.
        </p>
        <table>
          <thead>
            <tr>
              <th>Thiết lập</th>
              <th>Hiện tại</th>
              <th>Cân bằng</th>
              <th>Nhẹ</th>
            </tr>
          </thead>
          <tbody>
            {perf &&
              [
                "Tầm nhìn (chunk)",
                "Mô phỏng (chunk)",
                "Tầm nhìn thực thể",
                "Bóng thực thể",
                "Hạt",
              ].map((label, n) => (
                <tr key={label}>
                  <td>{label}</td>
                  {[perf.current, ...perf.profiles].map((v, k) => (
                    <td key={k}>{fmt(v[n], n)}</td>
                  ))}
                </tr>
              ))}
          </tbody>
        </table>
        <div className="flex gap-2">
          {names.map((s, n) => (
            <button
              key={s}
              className={n === 0 ? "primary" : ""}
              onClick={() => setChoice(n)}
            >
              {s}
            </button>
          ))}
        </div>
      </div>
      <div className="panel">
        <h3>Mod hiệu năng đang bật</h3>
        <p>
          {mods
            .filter(
              (m) =>
                m.active &&
                [
                  "sodium",
                  "c2me",
                  "immediatelyfast",
                  "dynamic_fps",
                  "lithium",
                  "modernfix",
                  "entityculling",
                  "moreculling",
                  "ferritecore",
                ].includes(m.id),
            )
            .map((m) => m.title)
            .join(" · ") || "Không phát hiện mod trong danh sách theo dõi."}
        </p>
      </div>
      <div className="panel">
        <h3>LumenFrames</h3>
        <p>
          Đo FPS và p99 mỗi 256 khung hình, kể cả menu. Đo bằng Rust hoặc Java
          dự phòng.
        </p>
        {perf?.stats && <code>{perf.stats}</code>}
        {mods.some((m) => m.id === "lumen_frames") ? (
          <p>Đã có trong danh sách mod.</p>
        ) : (
          i.version === "26.2" &&
          i.loader.startsWith("Fabric") && (
            <button onClick={() => run("meter", {}, true)}>
              Cài bộ đo thử nghiệm
            </button>
          )
        )}
      </div>
      {choice !== undefined && (
        <Modal close={() => setChoice(undefined)} title={names[choice]}>
          <p>
            Đóng game trước khi tiếp tục. Lumen lưu bản sao options.txt trong
            lumen-backups và chỉ thay đổi 5 mục trên.
          </p>
          <button
            className="primary"
            disabled={busy}
            onClick={() =>
              run("optimize", { profile: choice }, true).then(
                (ok) => ok && setChoice(undefined),
              )
            }
          >
            Xác nhận
          </button>
        </Modal>
      )}
    </>
  );
}
function Config({
  openAccount,
  i,
  lib,
  profile,
  setProfile,
  closePref,
  run,
  notify,
  busy,
}: Props) {
  const [cfg, setCfg] = useState({
      name: i.name,
      java: i.autoJava ? "" : i.java,
      gc: i.gc || "auto",
      adaptive: !!i.adaptive,
      gcLog: !!i.gcLog,
      compact: !!i.compact,
      ram: i.ram,
      width: i.width,
      height: i.height,
    }),
    [logs, setLogs] = useState({ log: "", alerts: [] as string[] }),
    [live, setLive] = useState(false),
    [tick, setTick] = useState(0);
  const pre = useRef<HTMLPreElement>(null);
  useEffect(() => {
    let stop = false,
      t = 0;
    const load = async () => {
      try {
        const v = await call<typeof logs>("diagnostics", i.id);
        if (!stop) setLogs(v);
      } catch (e) {
        notify(String(e));
      }
      if (!stop && live) t = window.setTimeout(load, 2500);
    };
    load();
    return () => {
      stop = true;
      clearTimeout(t);
    };
  }, [live, tick, i.id]);
  useEffect(() => {
    if (pre.current) pre.current.scrollTop = pre.current.scrollHeight;
  }, [logs.log]);
  return (
    <>
      <h2>Cài đặt</h2>
      <section className="panel">
        <div className="line">
          <h3>
            Tài khoản ·{" "}
            {profile === -1 ? "Microsoft" : lib.profiles[profile] || "Demo"}
          </h3>
          <button onClick={openAccount}>Tài khoản và skin</button>
        </div>
        {closePref}
        <div className="line">
          <strong>Màu giao diện</strong>
          <div className="tone-row">
            {[
              ["mint", "Bạc hà"],
              ["ice", "Băng"],
              ["sand", "Hổ phách"],
            ].map(([id, label]) => (
              <button
                key={id}
                data-tone={id}
                onClick={() => {
                  document.documentElement.dataset.theme = id;
                  localStorage.lumenTheme = id;
                }}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
      </section>
      <div className="panel">
        <h3>Instance · {i.id}</h3>
        <label>
          Tên trong Lumen
          <input
            value={cfg.name}
            onChange={(e) => setCfg({ ...cfg, name: e.target.value })}
          />
        </label>
        <label>
          Java
          <input
            placeholder="Tự chọn Java khi để trống"
            value={cfg.java}
            onChange={(e) => setCfg({ ...cfg, java: e.target.value })}
          />
        </label>
        <div className="grid grid-cols-3 gap-4">
          {(["ram", "width", "height"] as const).map((k, n) => (
            <label key={k}>
              {["RAM tối đa (MiB)", "Chiều rộng", "Chiều cao"][n]}
              <input
                type="number"
                min={[1024, 640, 360][n]}
                max={[32768, 7680, 4320][n]}
                value={cfg[k]}
                onChange={(e) => setCfg({ ...cfg, [k]: +e.target.value })}
              />
            </label>
          ))}
        </div>
        <MemoryOptions
          value={cfg}
          change={(v) => setCfg((old) => ({ ...old, ...v }))}
        />
        <div className="flex gap-2">
          <button
            className="primary"
            disabled={busy}
            onClick={() => run("save", cfg, true)}
          >
            Lưu cài đặt
          </button>
          <button onClick={() => run("check")}>Kiểm tra thư viện</button>
        </div>
      </div>
      <div className="panel">
        <div className="line">
          <h3>Nhật ký</h3>
          <button onClick={() => run("folder", { dir: "logs" })}>
            Log Java
          </button>
          <button onClick={() => run("folder", { dir: "crash-reports" })}>
            Crash reports
          </button>
          <Icon label="Làm mới log" onClick={() => setTick(tick + 1)}>
            <RefreshCw />
          </Icon>
        </div>
        <Switch
          label="Theo dõi console"
          on={live}
          onChange={() => setLive(!live)}
        />
        <pre ref={pre}>
          {live
            ? logs.log || "Chưa có log Java"
            : logs.alerts.join("\n") ||
              "Không thấy lỗi trong phần cuối latest.log."}
        </pre>
      </div>
    </>
  );
}
function Thumb({ id, file }: { id: string; file: string }) {
  const ref = useRef<HTMLDivElement>(null),
    [src, setSrc] = useState("");
  useEffect(() => {
    let alive = true;
    const obs = new IntersectionObserver(([v]) => {
      if (v.isIntersecting) {
        obs.disconnect();
        call<string>("thumb", id, { file })
          .then((x) => alive && setSrc(x))
          .catch(() => {});
      }
    });
    obs.observe(ref.current!);
    return () => {
      obs.disconnect();
      alive = false;
    };
  }, [id, file]);
  return (
    <div ref={ref} className="thumb">
      {src ? <img src={src} alt="" /> : <Image />}
    </div>
  );
}
function Files({ page, i, run, notify, go, busy, play, lib, profile }: Props) {
  const [files, setFiles] = useState<Item[]>();
  useEffect(() => {
    call<Item[]>("files", i.id, { dir: page })
      .then(setFiles)
      .catch((e) => notify(String(e)));
  }, [page, i.id]);
  return (
    <>
      <div className="line">
        <button onClick={() => go("mods")}>
          <ChevronLeft />
          Về mod
        </button>
        <div className="flex-1" />
        {["shaderpacks", "resourcepacks"].includes(page) && (
          <button
            disabled={busy}
            onClick={() =>
              run("local", { kind: page === "shaderpacks" ? 3 : 2 }, true)
            }
          >
            Thêm ZIP
          </button>
        )}
        <button onClick={() => run("folder", { dir: page })}>
          <FolderOpen />
          Mở thư mục
        </button>
      </div>
      {["shaderpacks", "resourcepacks"].includes(page) && (
        <p>
          Tạm ẩn đổi đuôi ZIP thành .disabled. Sau khi khôi phục, chọn gói trong
          game.
          {page === "shaderpacks" && (
            <button onClick={() => go("Hiệu năng")}>Thiết lập Iris</button>
          )}
        </p>
      )}
      {files?.length === 0 && (
        <div className="empty">Thư mục này đang trống.</div>
      )}
      {files?.map((f) => (
        <div className="line panel" key={f.name}>
          {page === "screenshots" ? (
            <Thumb id={i.id} file={f.name} />
          ) : f.folder ? (
            <Folder />
          ) : (
            <File />
          )}
          <span className="flex-1 truncate">{f.name}</span>
          {["shaderpacks", "resourcepacks"].includes(page) &&
            !f.folder &&
            /\.zip(\.disabled)?$/.test(f.name) && (
              <button
                disabled={busy}
                onClick={() => run("pack", { file: f.name, dir: page }, true)}
              >
                {f.name.endsWith(".disabled") ? "Khôi phục" : "Tạm ẩn"}
              </button>
            )}
          {f.world && (
            <button
              disabled={busy || (!lib.profiles.length && profile !== -1)}
              onClick={() => play(i.id, { world: f.name })}
            >
              Vào thế giới
            </button>
          )}
          {f.world && (
            <button onClick={() => run("world", { file: f.name })}>
              Sao lưu ZIP
            </button>
          )}
          {!f.folder && ["shaderpacks", "resourcepacks"].includes(page) && (
            <button
              title="Đối chiếu SHA-512 với Modrinth"
              onClick={async () => {
                try {
                  const project_id = await call("identify", i.id, {
                    dir: page,
                    file: f.name,
                  });
                  sessionStorage.lumenDetails = JSON.stringify({
                    project_id,
                    kind: page === "shaderpacks" ? 3 : 2,
                    dir: page,
                    title: f.name,
                  });
                  go("Khám phá");
                } catch (e) {
                  notify(String(e));
                }
              }}
            >
              Chi tiết
            </button>
          )}
          <button onClick={() => run("view", { file: f.name, dir: page })}>
            Xem
          </button>
        </div>
      ))}
    </>
  );
}
export default function Pages(p: Props) {
  const Page =
    (
      {
        "Khám phá": Browser,
        "Cài đặt": Config,
        "Hiệu năng": Tuning,
      } as Record<string, typeof Browser>
    )[p.page] ?? Files;
  return (
    <section className="pages scroll">
      <div className="page-body">
        <Page {...p} />
      </div>
    </section>
  );
}
