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
          notify("Đã đăng nhập " + p);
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
    <Modal title="Tài khoản" close={close}>
      <div className="segments">
        {["Offline", "Microsoft", "Skin offline"].map((label, k) => (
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
              Đặt {current} làm mặc định
            </button>
          )}
          <label>
            Tên người chơi mới
            <input
              maxLength={16}
              value={name}
              placeholder="3–16 ký tự, số hoặc _"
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
            Tạo hồ sơ offline
          </button>
          <p>
            Hồ sơ mới có UUID riêng. Chọn lại tên cũ để giữ dữ liệu người chơi
            trong world.
          </p>
        </>
      ) : tab === 1 ? (
        <>
          {online ? (
            <>
              <h3>{online} · Minecraft Java</h3>
              <button onClick={() => setProfile(-1)} disabled={profile === -1}>
                {profile === -1 ? "Đang sử dụng" : "Chọn tài khoản"}
              </button>
              <button
                onClick={async () => {
                  await call("msLogout");
                  setOnline("");
                  setProfile(0);
                }}
              >
                Đăng xuất
              </button>
            </>
          ) : code ? (
            <>
              <p>
                Chỉ nhập mã này trên trang Microsoft do bạn mở. Kiểm tra tên ứng
                dụng trước khi xác nhận.
              </p>
              <strong className="device">{code}</strong>
              <button
                className="primary"
                onClick={() => run("browser", { site: "login" })}
              >
                Mở Microsoft <ExternalLink />
              </button>
              <p>Đang chờ xác nhận… Giữ hộp thoại này mở.</p>
              <button
                onClick={() => {
                  setCode("");
                  void call("msLogout");
                }}
              >
                Hủy
              </button>
            </>
          ) : (
            <>
              <p>
                Dùng tài khoản sở hữu Minecraft Java. Phiên chỉ giữ trong bộ nhớ
                đến khi thoát Lumen. Tắt “Đóng Lumen khi chơi” nếu muốn giữ
                phiên.
              </p>
              <label>
                Application ID công khai của Lumen
                <input
                  value={client}
                  onChange={(e) => setClient(e.target.value)}
                  placeholder="xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
                />
              </label>
              <p>
                Cần ứng dụng Microsoft cho phép đăng nhập bằng mã thiết bị và có
                quyền Minecraft Services. Không nhập mật khẩu hoặc client
                secret.
              </p>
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
                {pending ? "Đang lấy mã…" : "Đăng nhập bằng Microsoft"}
              </button>
              {error && <p role="alert">{error}</p>}
            </>
          )}
        </>
      ) : !current || !i ? (
        <p>Chọn instance và hồ sơ offline trước.</p>
      ) : (
        <>
          <h3>
            {current} · {i.name}
          </h3>
          <p>
            Skin cục bộ qua OfflineSkins. Người chơi khác không tự thấy skin
            này. Ảnh PNG 64×64 hoặc 64×32, tối đa 1 MiB.
          </p>
          {!skin?.active &&
            (skin ? (
              <p>Bật OfflineSkins trong tab Mod.</p>
            ) : i.version === "26.2" && i.loader.startsWith("Fabric") ? (
              <>
                <p>
                  Yêu cầu Fabric Loader 0.19.3+ và Fabric API 0.152.0+26.2. Chỉ
                  cài mod từ nguồn bạn tin tưởng.
                </p>
                <button
                  disabled={busy}
                  onClick={() => run("skinMod", {}, true)}
                >
                  Cài OfflineSkins từ Modrinth
                </button>
              </>
            ) : (
              <p>
                Chưa có tích hợp tự cài cho bản này. Cần mod tương thích đọc
                config/offlineskins.
              </p>
            ))}
          <button
            disabled={busy}
            onClick={() => run("skin", { index: profile })}
          >
            <Image />
            Chọn PNG trên máy
          </button>
          <label>
            Hoặc liên kết ảnh trực tiếp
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
            Lưu skin từ link
          </button>
          <p>Đóng game trước khi lưu. Lumen sao lưu ảnh cũ dưới đuôi .bak.</p>
        </>
      )}
    </Modal>
  );
}
