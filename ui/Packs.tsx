import { useEffect, useState } from "react";
import { ArrowLeft, Box, Check, Download, Search } from "lucide-react";
import { call, type Run } from "./api";
type Pack = { id: string; name: string; image?: string; summary?: string };
type Release = {
  key: string;
  name: string;
  kind?: string;
  mc?: string;
  ram?: number;
};
type Preview = {
  count: number;
  size: number;
  loader: string;
  build: string;
  mc: string;
};
export function Packs({
  original,
  site,
  group,
  run,
  close,
  lock,
}: {
  original?: import("./api").Instance;
  site: string;
  group: string;
  run: Run;
  close: () => void;
  lock: (b: boolean) => void;
}) {
  const [query, search] = useState(""),
    [list, show] = useState<Pack[]>([]),
    [pack, pick] = useState<Pack | undefined>(
      original?.source
        ? { id: original.source.pack, name: original.name }
        : undefined,
    ),
    [rows, versions] = useState<Release[]>([]),
    [summary, describe] = useState(""),
    [release, select] = useState(""),
    [name, rename] = useState(original?.name || ""),
    [plan, preview] = useState<Preview>(),
    [error, fail] = useState(""),
    [loading, load] = useState(true),
    [retry, refresh] = useState(0),
    [busy, wait] = useState(false),
    [cancel, stop] = useState(false),
    [status, report] = useState({ total: 0, done: 0 });
  useEffect(() => {
    let alive = true;
    fail("");
    load(true);
    preview(undefined);
    const t = setTimeout(
      async () => {
        try {
          if (!pack) {
            const data = await call<Pack[]>("packSearch", "", {
              site,
              q: query,
            });
            if (alive) show(data);
          } else if (!release) {
            const d = await call<{ summary: string; rows: Release[] }>(
              "packVersions",
              "",
              { site, pack: pack.id },
            );
            if (alive) {
              versions(d.rows);
              describe(d.summary || pack.summary || "");
            }
          } else {
            const d = await call<Preview>("packPreview", "", {
              site,
              pack: pack.id,
              release,
            });
            if (alive) preview(d);
          }
        } catch (e) {
          if (alive) fail(String(e));
        } finally {
          if (alive) load(false);
        }
      },
      pack ? 0 : 310,
    );
    return () => {
      alive = false;
      clearTimeout(t);
    };
  }, [site, query, pack, release, retry]);
  useEffect(() => {
    if (!busy) return;
    let active = true;
    const t = setInterval(
      () =>
        call<typeof status>("packProgress")
          .then((s) => {
            if (active) report(s);
          })
          .catch(() => {}),
      500,
    );
    return () => {
      active = false;
      clearInterval(t);
    };
  }, [busy]);
  async function install() {
    if (!pack || !plan || !name.trim()) return;
    wait(true);
    lock(true);
    report({ total: 0, done: 0 });
    stop(false);
    try {
      if (
        await run(
          "installPack",
          { site, pack: pack.id, release, name, group },
          true,
        )
      )
        close();
      else refresh((v) => v + 1);
    } finally {
      lock(false);
      wait(false);
    }
  }
  const item = rows.find((r) => r.key === release);
  return (
    <div className="native-packs">
      {!pack ? (
        <label className="pack-find">
          <Search />
          <input
            autoFocus
            aria-label={"Tìm gói " + site}
            value={query}
            onChange={(e) => search(e.target.value)}
            placeholder={"Tìm modpack trên " + site}
          />
        </label>
      ) : (
        <div className="pack-heading">
          <button
            disabled={busy}
            aria-label="Quay lại danh sách"
            onClick={() => {
              if (release) select("");
              else pick(undefined);
            }}
          >
            <ArrowLeft />
          </button>
          <strong>{pack.name}</strong>
          <small>{site}</small>
        </div>
      )}
      {loading ? (
        <p role="status">
          Đang tải {release ? "danh sách tệp" : pack ? "phiên bản" : site}…
        </p>
      ) : error ? (
        <>
          <p role="alert">{error}</p>
          <button onClick={() => refresh((v) => v + 1)}>Thử lại</button>
        </>
      ) : !pack ? (
        <div className="pack-results scroll">
          {!list.length && <p>Không có gói phù hợp.</p>}
          {list.map((p) => (
            <button
              key={p.id}
              onClick={() => {
                pick(p);
                rename(p.name.replace(/[\\/:*?"<>|=]/g, " ").trim());
              }}
            >
              <span className="pack-thumb">
                <Box />
                {p.image && (
                  <img
                    loading="lazy"
                    alt=""
                    src={p.image}
                    onError={(e) => (e.currentTarget.hidden = true)}
                  />
                )}
              </span>
              <span>
                <strong>{p.name}</strong>
                <small>{p.summary || site}</small>
              </span>
            </button>
          ))}
        </div>
      ) : !release ? (
        <>
          {summary && <p className="pack-summary scroll">{summary}</p>}
          <strong>Chọn phiên bản</strong>
          <div className="pack-results scroll">
            {!rows.length && <p>Không có phiên bản công khai.</p>}
            {rows.map((r) => (
              <button key={r.key} onClick={() => select(r.key)}>
                <strong>
                  {r.name}
                  {original?.source?.release === r.key ? " · Đã cài" : ""}
                </strong>
                <small>
                  {[
                    r.kind,
                    r.mc && "Minecraft " + r.mc,
                    r.ram && r.ram + " MiB",
                  ]
                    .filter(Boolean)
                    .join(" · ")}
                </small>
              </button>
            ))}
          </div>
        </>
      ) : (
        plan && (
          <>
            <div className="pack-recap">
              <strong>
                <Check /> {item?.name} · Minecraft {plan.mc}
              </strong>
              <p>
                {plan.loader} {plan.build} · {plan.count} tệp{" "}
                {plan.size > 0
                  ? " · " + (plan.size / 1048576).toFixed(1) + " MiB"
                  : ""}
              </p>
            </div>
            <label>
              Tên instance
              <input
                maxLength={90}
                disabled={busy}
                value={name}
                onChange={(e) => rename(e.target.value)}
              />
            </label>
            {busy ? (
              <>
                <progress
                  max={status.total || plan.count}
                  value={status.done}
                />
                <div className="line">
                  <span role="status">
                    {cancel
                      ? "Đang hủy…"
                      : status.done === plan.count
                        ? "Đang giải nén…"
                        : "Đã tải " + status.done + " / " + plan.count}
                  </span>
                  <button
                    disabled={cancel}
                    onClick={async () => {
                      stop(true);
                      try {
                        await call("packProgress", "", { cancel: true });
                      } catch {
                        stop(false);
                      }
                    }}
                  >
                    Hủy tải
                  </button>
                </div>
              </>
            ) : (
              <>
                <p>
                  Chỉ cài gói từ tác giả bạn tin tưởng. Lumen tạo instance mới
                  và giữ nguyên các bản hiện có.
                </p>
                <button
                  className="primary"
                  disabled={!name.trim()}
                  onClick={install}
                >
                  <Download />
                  Tải và cài đặt
                </button>
              </>
            )}
          </>
        )
      )}
    </div>
  );
}
