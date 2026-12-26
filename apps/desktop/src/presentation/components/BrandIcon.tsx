import {
  siAirtable,
  siAsana,
  siAtlassian,
  siBitbucket,
  siBrave,
  siCircleci,
  siClickup,
  siCloudflare,
  siCoderabbit,
  siConfluence,
  siConvex,
  siDatadog,
  siDiscord,
  siDocker,
  siElastic,
  siExpo,
  siFigma,
  siFirebase,
  siGit,
  siGitea,
  siGithub,
  siGitlab,
  siGooglechrome,
  siGooglecloud,
  siGrafana,
  siHubspot,
  siHuggingface,
  siIntercom,
  siJenkins,
  siJira,
  siKubernetes,
  siLinear,
  siMiro,
  siMongodb,
  siNeon,
  siNetlify,
  siNewrelic,
  siNotion,
  siPagerduty,
  siPostgresql,
  siPosthog,
  siPostman,
  siPrisma,
  siRedis,
  siSentry,
  siShopify,
  siSnyk,
  siStripe,
  siSupabase,
  siTerraform,
  siTrello,
  siUpstash,
  siVercel,
  siZapier,
  siZoom,
} from "simple-icons";
import { cn } from "@/presentation/lib/cn";

const brands = new Map(
  [
    siAirtable,
    siAsana,
    siAtlassian,
    siBitbucket,
    siBrave,
    siCircleci,
    siClickup,
    siCloudflare,
    siCoderabbit,
    siConfluence,
    siConvex,
    siDatadog,
    siDiscord,
    siDocker,
    siElastic,
    siExpo,
    siFigma,
    siFirebase,
    siGit,
    siGitea,
    siGithub,
    siGitlab,
    siGooglechrome,
    siGooglecloud,
    siGrafana,
    siHubspot,
    siHuggingface,
    siIntercom,
    siJenkins,
    siJira,
    siKubernetes,
    siLinear,
    siMiro,
    siMongodb,
    siNeon,
    siNetlify,
    siNewrelic,
    siNotion,
    siPagerduty,
    siPostgresql,
    siPosthog,
    siPostman,
    siPrisma,
    siRedis,
    siSentry,
    siShopify,
    siSnyk,
    siStripe,
    siSupabase,
    siTerraform,
    siTrello,
    siUpstash,
    siVercel,
    siZapier,
    siZoom,
  ].map((icon) => [icon.slug, icon]),
);

/** Black brands disappear on the dark theme, so they get this tile instead. */
const DARK_TILE = "24292f";

/** Above this brightness (0-255) the mark is drawn dark. */
const BRIGHT = 165;

function isBright(hex: string): boolean {
  const value = Number.parseInt(hex, 16);
  const [red, green, blue] = [(value >> 16) & 255, (value >> 8) & 255, value & 255];
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue > BRIGHT;
}

function initials(name: string): string {
  const [first = "", second = ""] = name.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  return (second ? first.slice(0, 1) + second.slice(0, 1) : first.slice(0, 2)).toUpperCase();
}

type BrandIconProps = { name: string; slug?: string | null; className?: string };

/** Logo of a service on a tile of its color (Simple Icons), or its initials. */
export function BrandIcon({ name, slug, className }: BrandIconProps) {
  const brand = brands.get(slug ?? "");
  const tile = cn(
    "inline-grid size-9 shrink-0 place-items-center rounded-lg text-xs font-semibold",
    brand ? null : "border bg-muted text-muted-foreground",
    className,
  );
  if (!brand) {
    return (
      <span aria-hidden="true" className={tile}>
        {initials(name)}
      </span>
    );
  }
  const hex = ["000000", "181717"].includes(brand.hex) ? DARK_TILE : brand.hex;
  return (
    <span aria-hidden="true" className={tile} style={{ background: `#${hex}` }}>
      <svg viewBox="0 0 24 24" className="size-1/2" aria-hidden="true">
        <path d={brand.path} fill={isBright(hex) ? "#14161f" : "#ffffff"} />
      </svg>
    </span>
  );
}
