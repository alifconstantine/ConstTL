import { getProviderSvg } from "@consttl/ui/provider-logos";

interface ProviderLogoProps {
  brandIcon: string;
  size?: number;
}

export function ProviderLogo({ brandIcon, size = 20 }: ProviderLogoProps) {
  return (
    <span
      className="provider-logo"
      style={{ width: size, height: size }}
      aria-hidden="true"
      dangerouslySetInnerHTML={{ __html: getProviderSvg(brandIcon) }}
    />
  );
}
