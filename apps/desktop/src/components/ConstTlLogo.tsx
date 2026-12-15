interface ConstTlLogoProps {
  size?: number;
  showWordmark?: boolean;
}

export function ConstTlLogo({ size = 22, showWordmark = true }: ConstTlLogoProps) {
  return (
    <span className="const-brand">
      <span className="const-brand-mark" style={{ width: size, height: size }} aria-hidden="true">
        <img
          src="/const-logo-dark-transparent.png"
          alt=""
          width={size}
          height={size}
          draggable={false}
          className="const-logo-img const-logo-dark"
        />
        <img
          src="/const-logo-light-transparent.png"
          alt=""
          width={size}
          height={size}
          draggable={false}
          className="const-logo-img const-logo-light"
        />
      </span>
      {showWordmark && <span className="const-brand-name">constTL</span>}
    </span>
  );
}
