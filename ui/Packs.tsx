import { tr } from "./i18n";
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
            aria-label={tr("find_packs_on") + site}
            value={query}
            onChange={(e) => search(e.target.value)}
            placeholder={tr("find_modpacks_on") + site}
          />
        </label>
      ) : (
        <div className="pack-heading">
          <button
            disabled={busy}
            aria-label={tr("back_to_list")}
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
          {tr("loading_2")}{" "}
          {release ? tr("file_list") : pack ? tr("versions_2") : site}…
        </p>
      ) : error ? (
        <>
          <p role="alert">{error}</p>
          <button onClick={() => refresh((v) => v + 1)}>
            {tr("try_again")}
          </button>
        </>
      ) : !pack ? (
        <div className="pack-results scroll">
          {!list.length && <p>{tr("no_matching_packs")}</p>}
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
          <strong>{tr("select_version")}</strong>
          <div className="pack-results scroll">
            {!rows.length && <p>{tr("no_public_releases")}</p>}
            {rows.map((r) => (
              <button key={r.key} onClick={() => select(r.key)}>
                <strong>
                  {r.name}
                  {original?.source?.release === r.key ? tr("installed") : ""}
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
                {plan.loader} {plan.build} · {plan.count} {tr("files")}{" "}
                {plan.size > 0
                  ? " · " + (plan.size / 1048576).toFixed(1) + " MiB"
                  : ""}
              </p>
            </div>
            <label>
              {tr("instance_name")}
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
                      ? tr("canceling")
                      : status.done === plan.count
                        ? tr("extracting")
                        : tr("downloaded") + status.done + " / " + plan.count}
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
                    {tr("cancel_download")}
                  </button>
                </div>
              </>
            ) : (
              <>
                <p>{tr("only_install_packs_from_trusted_authors")}</p>
                <button
                  className="primary"
                  disabled={!name.trim()}
                  onClick={install}
                >
                  <Download />
                  {tr("download_and_install")}
                </button>
              </>
            )}
          </>
        )
      )}
    </div>
  );
}
