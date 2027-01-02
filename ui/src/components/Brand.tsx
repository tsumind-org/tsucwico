/**
 * Brand marks (tsumind-standards BRAND_ASSETS.md section 15, ticket LG1).
 *
 * - `Brand`: the PRODUCT - the TsuCwico logo and name, as in the header of
 *   cwico.tsumind.com. Used wherever the app identifies itself: header, About,
 *   empty state, update and error screens. Opens the product site.
 * - `MakerBrand`: the "made by" block - the current TsuMIND logo (as in the
 *   website footer, 15.5), opening tsumind.com.
 *
 * Images come from the brand pipeline (`website/scripts/brand-assets.mjs`
 * writes `ui/public/brand/`; CI runs it with `--check`). The name is text,
 * so it scales with the user's font size and stays selectable.
 */

import { openMakerSite, openProductSite } from "../api";
import { BADGE_LABEL, type BadgeLevel } from "../gate";

export type BrandSize = "sm" | "md" | "lg";

const SIZES: Record<BrandSize, { logo: string; word: string; gap: string }> = {
  sm: { logo: "h-6 w-6", word: "text-[15px]", gap: "gap-1.5" },
  md: { logo: "h-9 w-9", word: "text-xl", gap: "gap-2.5" },
  lg: { logo: "h-16 w-16", word: "text-4xl", gap: "gap-4" },
};

interface BrandProps {
  size?: BrandSize;
  /** Shown next to the name from `sm` screens up. */
  tagline?: string;
  className?: string;
  /** `false`: the logo only, not a link - the version gate allows exactly two
   *  controls (APP_INTEGRITY 2.2). */
  linked?: boolean;
  /** "Out of date" badge at the logo's lower right corner (APP_INTEGRITY 2.6). */
  badge?: BadgeLevel | null;
  // Chỉ chữ, không logo: logo sản phẩm chỉ hiện một lần trong cửa sổ (DESIGN_SYSTEM 5.1).
  logoless?: boolean;
}

function Badge({ level }: { level: BadgeLevel }) {
  return (
    <picture>
      <source srcSet={`./update-badge/${level}-hc.png`} media="(forced-colors: active)" />
      <img
        src={`./update-badge/${level}.png`}
        alt={BADGE_LABEL[level]}
        title={BADGE_LABEL[level]}
        className="absolute bottom-0 right-0 h-1/2 w-1/2"
      />
    </picture>
  );
}

function Mark({
  href,
  label,
  logo,
  name,
  onOpen,
  size = "md",
  tagline,
  className = "",
  linked = true,
  badge = null,
  logoless = false,
}: BrandProps & { href: string; label: string; logo: string; name: string; onOpen: () => Promise<unknown> }) {
  const scale = SIZES[size];
  // A button, not a link: no context menu entry can open the address without the confirmation dialog.
  const open = () => {
    void onOpen();
  };
  if (!linked) {
    return (
      <span className={`inline-flex items-center ${scale.gap} px-1 py-0.5 ${className}`}>
        <span className="relative shrink-0">
          <img src={logo} alt="" aria-hidden="true" className={`${scale.logo} object-contain`} />
          {badge && <Badge level={badge} />}
        </span>
        <span className={`${scale.word} font-semibold leading-none tracking-tight`} style={{ color: "var(--text-primary)" }}>
          {name}
        </span>
      </span>
    );
  }
  return (
    <button
      type="button"
      onClick={open}
      title={href.replace("https://", "")}
      className={`group inline-flex items-center ${scale.gap} rounded-[var(--r-control)] px-1 py-0.5 no-underline hover:bg-[var(--bg-hover)] active:bg-[var(--bg-subtle)] ${className}`}
    >
      {!logoless && (
        <span className="relative shrink-0">
          <img
            src={logo}
            alt=""
            aria-hidden="true"
            className={`${scale.logo} object-contain`}
          />
          {badge && <Badge level={badge} />}
        </span>
      )}
      <span className={`${scale.word} font-semibold leading-none tracking-tight`} style={{ color: "var(--text-primary)" }}>
        {name}
      </span>
      {tagline && (
        <span className="ml-1 hidden text-[13px] font-normal sm:inline" style={{ color: "var(--text-muted)" }}>
          {tagline}
        </span>
      )}
      {/* Accessible name = visible text + this hint (WCAG 2.5.3 label in name; an aria-label dropped the tagline). */}
      <span className="sr-only"> - {label}</span>
    </button>
  );
}

export function Brand(props: BrandProps) {
  return (
    <Mark
      {...props}
      href="https://cwico.tsumind.com"
      label="mở cwico.tsumind.com / open cwico.tsumind.com"
      logo="./brand/logo-cwico-256.png"
      name="TsuCwico"
      onOpen={openProductSite}
    />
  );
}

export function MakerBrand(props: BrandProps) {
  return (
    <Mark
      {...props}
      href="https://tsumind.com"
      label="mở tsumind.com / open tsumind.com"
      logo="./brand/logo-tsumind-96.png"
      name="TsuMIND"
      onOpen={openMakerSite}
    />
  );
}
