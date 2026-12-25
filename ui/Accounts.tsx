import { tr } from "./i18n";
import { useEffect, useState } from "react";
import { call, type Screen, type Library, type Mod } from "./api";
import { Modal } from "./shared";
import { Check, UserPlus, ExternalLink, Image, Link2 } from "lucide-react";
type Props = Screen & {
  lib: Library;
  mods: Mod[];
  profile: number;
  setProfile: (v: number) => void;
  online: string;
  setOnline: (s: string) => void;
  close: () => void;
};
export default function Accounts({
  lib,
  mods,
  profile,
  setProfile,
  online,
  setOnline,
  close,
  run,
  notify,
  busy,
  i,
}: Props) {
  const [tab, setTab] = useState(profile < 0 ? 1 : 0),
    [name, setName] = useState(""),
    [client, setClient] = useState(localStorage.msClient || ""),
    [code, setCode] = useState(""),
    [url, setUrl] = useState(""),
    [pending, setPending] = useState(false),
    [error, setError] = useState("");
  useEffect(() => {
    if (!code) return;
    let stop = false,
      t = 0;
    async function poll() {
      try {
        const p = await call<string | null>("msPoll");
        if (stop) return;
        if (p) {
          setOnline(p);
          setProfile(-1);
          setCode("");
          notify(tr("signed_in_as") + p);
        } else t = window.setTimeout(poll, 5000);
      } catch (e) {
        if (!stop) {
          setError(String(e));
          setCode("");
        }
      }
    }
    t = window.setTimeout(poll, 5100);
    return () => {
      stop = true;
      clearTimeout(t);
    };
  }, [code]);
  const skin = mods.find((m) => m.id === "offline-skins");
  const current = lib.profiles[profile];
  return (
    <Modal title={tr("accounts")} close={close}>
      <div className="segments">
        {[tr("offline"), "Microsoft", tr("offline_skin")].map((label, k) => (
          <button key={k} aria-pressed={tab === k} onClick={() => setTab(k)}>
            {label}
          </button>
        ))}
      </div>
      {tab === 0 ? (
        <>
          <div className="choices">
            {lib.profiles.map((p, k) => (
              <button
                key={k}
                aria-pressed={profile === k}
                onClick={() => setProfile(k)}
              >
                {p}
                {profile === k && <Check />}
              </button>
            ))}
          </div>
          {current && (
            <button
              disabled={busy}
              onClick={async () => {
                if (await run("profile", { index: profile }, true))
                  setProfile(0);
              }}
            >
              {tr("set")} {current} {tr("as_default")}
            </button>
          )}
          <label>
            {tr("new_player_name")}
            <input
              maxLength={16}
              value={name}
              placeholder={tr("3_16_letters_digits_or_underscores")}
              onChange={(e) => setName(e.target.value)}
            />
          </label>
          <button
            className="primary"
            disabled={busy || !name.trim()}
            onClick={async () => {
              if (await run("newOffline", { name: name.trim() }, true)) {
                setName("");
                setProfile(0);
              }
            }}
          >
            <UserPlus />
            {tr("create_offline_profile")}
          </button>
          <p>{tr("each_new_profile_gets_a_unique")}</p>
        </>
      ) : tab === 1 ? (
        <>
          {online ? (
            <>
              <h3>{online} · Minecraft Java</h3>
              <button onClick={() => setProfile(-1)} disabled={profile === -1}>
                {profile === -1 ? tr("in_use") : tr("select_account")}
              </button>
              <button
                onClick={async () => {
                  await call("msLogout");
                  setOnline("");
                  setProfile(0);
                }}
              >
                {tr("sign_out")}
              </button>
            </>
          ) : code ? (
            <>
              <p>{tr("enter_this_code_only_on_the")}</p>
              <strong className="device">{code}</strong>
              <button
                className="primary"
                onClick={() => run("browser", { site: "login" })}
              >
                {tr("open_microsoft")} <ExternalLink />
              </button>
              <p>{tr("waiting_for_confirmation_keep_this_window")}</p>
              <button
                onClick={() => {
                  setCode("");
                  void call("msLogout");
                }}
              >
                {tr("cancel")}
              </button>
            </>
          ) : (
            <>
              <p>{tr("use_an_account_that_owns_minecraft")}</p>
              <label>
                {tr("lumen_public_application_id")}
                <input
                  value={client}
                  onChange={(e) => setClient(e.target.value)}
                  placeholder="xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
                />
              </label>
              <p>{tr("the_microsoft_app_needs_device_code")}</p>
              <button
                className="primary"
                disabled={pending || !client.trim()}
                onClick={async () => {
                  setError("");
                  setPending(true);
                  try {
                    const data = await call<{ code: string }>("msStart", "", {
                      client: client.trim(),
                    });
                    localStorage.msClient = client.trim();
                    setCode(data.code);
                  } catch (e) {
                    setError(String(e));
                  } finally {
                    setPending(false);
                  }
                }}
              >
                {pending ? tr("getting_code") : tr("sign_in_with_microsoft")}
              </button>
              {error && <p role="alert">{error}</p>}
            </>
          )}
        </>
      ) : !current || !i ? (
        <p>{tr("select_an_instance_and_offline_profile")}</p>
      ) : (
        <>
          <h3>
            {current} · {i.name}
          </h3>
          <p>{tr("offlineskins_applies_locally_others_may_not")}</p>
          {!skin?.active &&
            (skin ? (
              <p>{tr("enable_offlineskins_in_mods")}</p>
            ) : i.version === "26.2" && i.loader.startsWith("Fabric") ? (
              <>
                <p>{tr("requires_fabric_loader_0_19_3")}</p>
                <button
                  disabled={busy}
                  onClick={() => run("skinMod", {}, true)}
                >
                  {tr("install_offlineskins_from_modrinth")}
                </button>
              </>
            ) : (
              <p>{tr("automatic_installation_is_unavailable_for_this")}</p>
            ))}
          <button
            disabled={busy}
            onClick={() => run("skin", { index: profile })}
          >
            <Image />
            {tr("choose_local_png")}
          </button>
          <label>
            {tr("or_paste_a_direct_image_url")}
            <input
              type="url"
              placeholder="https://…/skin.png"
              value={url}
              onChange={(e) => setUrl(e.target.value)}
            />
          </label>
          <button
            disabled={busy || !url.trim().startsWith("https://")}
            className="primary"
            onClick={() => run("skin", { index: profile, url: url.trim() })}
          >
            <Link2 />
            {tr("save_skin_from_url")}
          </button>
          <p>{tr("close_the_game_first_lumen_backs")}</p>
        </>
      )}
    </Modal>
  );
}
