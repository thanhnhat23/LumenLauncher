import { tr, locale } from "./i18n";
import { useEffect, useState, useMemo } from "react";
import {
  ChevronLeft,
  ChevronRight,
  ExternalLink,
  Download,
  Box,
  Expand,
  Layers3,
  FileText,
  Images,
  Scale,
  Heart,
  UsersRound,
  CalendarDays,
  Monitor,
  Server,
} from "lucide-react";
import { marked } from "marked";
import DOMPurify from "dompurify";
import { call, type FileVersion, type Screen } from "./api";
import { Modal } from "./shared";
import "./project.css";
type Shot = { url: string; thumb?: string; title?: string; caption?: string };
type Info = {
  title: string;
  icon?: string;
  authors?: string[];
  categories?: string[];
  games?: string[];
  loaders?: string[];
  summary?: string;
  body?: string;
  downloads?: number;
  followers?: number;
  gallery?: Shot[];
  updated?: string;
  created?: string;
  license?: string;
  licenseId?: string;
  licenseUrl?: string;
  client?: string;
  server?: string;
};
type Card = {
  project_id: string;
  title: string;
  author?: string;
  description?: string;
  downloads?: number;
  icon_url?: string;
  gallery?: string[];
};
const image = (url?: string) =>
  !!url &&
  /^https:\/\/(cdn\.modrinth\.com|(?:media|mediafilez|edge)\.forgecdn\.net)\//.test(
    url,
  );
const date = (s?: string) =>
  s && Number.isFinite(Date.parse(s))
    ? new Date(s).toLocaleDateString(locale)
    : "—";
const sides: Record<string, string> = {
  required: tr("required"),
  optional: tr("optional"),
  unsupported: tr("unsupported"),
  unknown: tr("unknown"),
};
function Description({ text, html }: { text: string; html: boolean }) {
  const clean = useMemo(() => {
    const raw = html ? text : marked.parse(text, { async: false });
    const node = DOMPurify.sanitize(raw, {
      RETURN_DOM_FRAGMENT: true,
      ALLOWED_TAGS: [
        "h1",
        "h2",
        "h3",
        "h4",
        "p",
        "blockquote",
        "li",
        "ul",
        "ol",
        "strong",
        "b",
        "em",
        "i",
        "pre",
        "code",
        "table",
        "tbody",
        "thead",
        "tr",
        "td",
        "th",
        "br",
        "hr",
        "img",
        "details",
        "summary",
        "del",
        "div",
        "span",
      ],
      ALLOWED_ATTR: ["alt", "src"],
      ALLOW_DATA_ATTR: false,
    });
    if (!node) return "";
    node.querySelectorAll("img").forEach((img) => {
      if (!image(img.getAttribute("src") || "")) img.remove();
      else {
        img.loading = "lazy";
        img.referrerPolicy = "no-referrer";
      }
    });
    const root = document.createElement("div");
    root.append(node);
    return root.innerHTML;
  }, [text, html]);
  return (
    <div className="project-copy" dangerouslySetInnerHTML={{ __html: clean }} />
  );
}
export function ProjectPage({
  i,
  source,
  kind,
  card,
  back,
  run,
  busy,
  web,
}: Pick<Screen, "i" | "run" | "busy"> & {
  source: string;
  kind: number;
  card: Card;
  back: () => void;
  web: (id: string) => unknown;
}) {
  const [data, show] = useState<Info>(),
    [tab, select] = useState(0),
    [error, fail] = useState(""),
    [retry, reload] = useState(0),
    [zoom, setZoom] = useState<number>(),
    [files, versions] = useState<FileVersion[]>(),
    [issue, warn] = useState("");
  const id = card.project_id,
    cf = source === "curse",
    label = cf ? "CurseForge" : "Modrinth";
  useEffect(() => {
    let active = true;
    fail("");
    call<Info>("projectDetails", i.id, { source, project: id })
      .then((d) => {
        if (active) show(d);
      })
      .catch((e) => {
        if (active) fail(String(e));
      });
    return () => {
      active = false;
    };
  }, [source, id, i.id, retry]);
  useEffect(() => {
    if (tab !== 2 || (cf && kind === 1)) return;
    let active = true;
    warn("");
    versions(undefined);
    call<FileVersion[]>("releases", i.id, { kind, source, project: id })
      .then((d) => {
        if (active) versions(d);
      })
      .catch((e) => {
        if (active) warn(String(e));
      });
    return () => {
      active = false;
    };
  }, [source, kind, i.id, id, tab, cf, retry]);
  const gallery: Shot[] = (
    data?.gallery ||
    card.gallery?.map((url) => ({ url })) ||
    []
  ).filter((x) => image(x.url));
  const move = (n: number) =>
    setZoom((x) => ((x || 0) + gallery.length + n) % gallery.length);
  useEffect(() => {
    if (zoom === undefined) return;
    function key(e: KeyboardEvent) {
      if (e.key === "ArrowLeft") move(-1);
      if (e.key === "ArrowRight") move(1);
    }
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [zoom, gallery.length]);
  const shot = zoom === undefined ? undefined : gallery[zoom];
  const icon = data?.icon || card.icon_url;
  const title = data?.title || card.title;
  const summary = data?.summary || card.description || "";
  const facts = [
    [tr("authors"), data?.authors?.join(", ") || card.author],

    [tr("update"), date(data?.updated)],
    [tr("published"), date(data?.created)],

    [tr("client"), sides[data?.client || ""]],
    [tr("server"), sides[data?.server || ""]],
  ];
  return (
    <article className="project-page">
      <div className="pd-top">
        <button className="project-back" onClick={back}>
          <ChevronLeft />
          {tr("back")}
        </button>
        <span>
          {i.name} <b>/</b> {i.version} · {i.loader}
        </span>
      </div>
      <div className="pd-summary">
        <div className="project-logo">
          <Box />
          {image(icon) && (
            <img
              alt=""
              src={icon}
              onError={(e) => (e.currentTarget.hidden = true)}
            />
          )}
        </div>
        <div className="pd-title">
          <small>
            {label} ·{" "}
            {
              [tr("mods"), tr("modpack"), tr("resource_packs"), tr("shaders")][
                kind
              ]
            }
          </small>
          <h2>{title}</h2>
          <div className="pd-stats">
            {(data?.downloads ?? card.downloads) != null && (
              <span>
                <Download />
                {(data?.downloads ?? card.downloads)?.toLocaleString(
                  locale,
                )}{" "}
                {tr("downloads")}
              </span>
            )}
            {data?.followers != null && (
              <span>
                <Heart />
                {data.followers.toLocaleString(locale)} {tr("followers")}
              </span>
            )}
          </div>
        </div>
        <button className="primary" onClick={() => select(2)}>
          <Download />
          {tr("select_version")}
        </button>
        {summary && <p>{summary}</p>}
      </div>
      <div className="pd-tabs">
        {[
          tr("overview"),
          tr("gallery") + (gallery.length ? " · " + gallery.length : ""),
          tr("version"),
          tr("license"),
        ].map((v, k) => {
          const I = [FileText, Images, Layers3, Scale][k];
          return (
            <button key={k} aria-pressed={tab === k} onClick={() => select(k)}>
              <I />
              {v}
            </button>
          );
        })}
      </div>
      {error && (
        <div className="line" role="alert">
          <p>{error}</p>
          <button onClick={() => reload((x) => x + 1)}>
            {tr("try_again")}
          </button>
        </div>
      )}
      {tab === 2 ? (
        <section className="project-releases">
          <p>
            {tr("filter_by_minecraft")} {i.version} · {i.loader}
            {tr("check_the_source_and_dependencies_before")}
          </p>
          {cf && kind === 1 ? (
            <p>{tr("direct_installation_of_curseforge_zip_packs")}</p>
          ) : issue ? (
            <div className="line">
              <p>{issue}</p>
              <button onClick={() => reload((v) => v + 1)}>
                {tr("try_again")}
              </button>
            </div>
          ) : !files ? (
            <p>{tr("fetching_versions")}</p>
          ) : !files.length ? (
            <p>{tr("no_compatible_direct_downloads")}</p>
          ) : (
            files.map((v) => (
              <div className="line panel" key={v.filename + v.version}>
                <div className="min-w-0 break-all">
                  {v.filename}
                  <small>
                    {v.version} · {v.type}
                  </small>
                  {v.deps?.map((d) => (
                    <button className="plain" key={d} onClick={() => web(d)}>
                      {tr("requires")} {d}
                      <ExternalLink />
                    </button>
                  ))}
                </div>
                <button
                  disabled={busy}
                  onClick={() =>
                    run(
                      "install",
                      {
                        hash:
                          v.hashes.sha512 ??
                          (v.hashes as { sha1?: string }).sha1 ??
                          "",
                        kind,
                      },
                      true,
                    )
                  }
                >
                  <Download />
                  {tr("download_install")}
                </button>
              </div>
            ))
          )}
        </section>
      ) : !data && !error ? (
        <p role="status">
          {tr("getting_details_from")} {label}…
        </p>
      ) : tab === 1 ? (
        <div className="project-gallery">
          {!gallery.length && (
            <p>
              {tr("no_images_from")} {label}.
            </p>
          )}
          {gallery.map((g, k) => (
            <button
              key={k}
              onClick={() => setZoom(k)}
              aria-label={tr("view_image") + (k + 1)}
            >
              <img
                src={image(g.thumb) ? g.thumb : g.url}
                alt={g.title || ""}
                loading="lazy"
              />
              <Expand />
              {g.title && <span>{g.title}</span>}
            </button>
          ))}
        </div>
      ) : tab === 3 ? (
        <section className="panel">
          <h3>
            {data?.license || data?.licenseId || tr("no_license_provided")}
          </h3>
          {data?.licenseId && <code>{data.licenseId}</code>}
          {data?.licenseUrl && (
            <p className="break-all select-text">{data.licenseUrl}</p>
          )}
          <p>{tr("check_the_author_s_terms_before")}</p>
          <button onClick={() => web(id)}>
            {tr("view_on_2")} {label}
            <ExternalLink />
          </button>
        </section>
      ) : (
        <div className="project-columns">
          <section>
            {gallery.length > 0 && (
              <div
                className={"pd-mosaic " + (gallery.length >= 3 ? "multi" : "")}
              >
                {gallery.slice(0, gallery.length >= 3 ? 3 : 1).map((g, k) => (
                  <button
                    key={k}
                    aria-label={
                      k === 0
                        ? tr("open_featured_image")
                        : tr("enlarge_image") + (k + 1)
                    }
                    onClick={() => setZoom(k)}
                  >
                    <img
                      src={g.url}
                      alt={g.title || title}
                      onError={(e) => {
                        e.currentTarget.hidden = true;
                      }}
                    />
                    {k === 2 && gallery.length > 3 ? (
                      <span>
                        +{gallery.length - 3} {tr("images")}
                      </span>
                    ) : (
                      <Expand />
                    )}
                  </button>
                ))}
              </div>
            )}
            <Description
              text={data?.body || summary || tr("no_description_yet")}
              html={cf}
            />
          </section>
          <div className="pd-info">
            <h3>{tr("project_details")}</h3>
            {facts.map(([key, value], n) => {
              const Badge = [
                UsersRound,
                CalendarDays,
                CalendarDays,
                Monitor,
                Server,
              ][n];
              return value && value !== "—" ? (
                <div className="pd-fact" key={key}>
                  <Badge />
                  <div>
                    <small>{key}</small>
                    <strong>{value}</strong>
                  </div>
                </div>
              ) : null;
            })}
            <button className="pd-fact pd-license" onClick={() => select(3)}>
              <Scale />
              <div>
                <small>{tr("license")}</small>
                <strong>
                  {data?.licenseId || data?.license || tr("not_provided")}
                </strong>
              </div>
            </button>
            {data?.loaders?.length ? (
              <div className="pd-tags">
                {data.loaders.map((t) => (
                  <span key={t}>{t}</span>
                ))}
              </div>
            ) : null}
            {data?.games?.length ? (
              <details>
                <summary>
                  Minecraft · {data.games.length} {tr("versions_3")}
                </summary>
                <p>{data.games.join(", ")}</p>
              </details>
            ) : null}
            {data?.categories?.length ? (
              <div className="pd-tags">
                {data.categories.map((t) => (
                  <span key={t}>{t}</span>
                ))}
              </div>
            ) : null}
            <button className="pd-source" onClick={() => web(id)}>
              {tr("view_on_2")} {label}
              <ExternalLink />
            </button>
          </div>
        </div>
      )}
      {shot && (
        <Modal title={shot.title || title} close={() => setZoom(undefined)}>
          <img
            className="project-zoom"
            src={shot.url}
            alt={shot.title || title}
          />
          {shot.caption && <p>{shot.caption}</p>}
          <div className="line">
            <button onClick={() => move(-1)} aria-label={tr("previous_image")}>
              <ChevronLeft />
            </button>
            {(zoom || 0) + 1} / {gallery.length}
            <button onClick={() => move(1)} aria-label={tr("next_image")}>
              <ChevronRight />
            </button>
          </div>
        </Modal>
      )}
    </article>
  );
}
