interface MascotSvgProps {
  size: number;
}

/**
 * Original artwork: a stylized terminal window with a prompt chevron and a
 * block cursor. Deliberately NOT derived from Warp's trademarked logo.
 */
export function WarpMascot({ size }: MascotSvgProps) {
  return (
    <svg
      viewBox="0 0 24 24"
      xmlns="http://www.w3.org/2000/svg"
      width={size}
      height={size}
      style={{ overflow: "visible" }}
    >
      {/* Terminal window frame */}
      <rect
        className="warp-frame"
        x="2"
        y="3"
        width="20"
        height="18"
        rx="3.5"
        fill="none"
        stroke="var(--mascot-icon-color)"
        strokeWidth="2"
      />
      {/* Prompt chevron */}
      <path
        className="warp-chevron"
        d="M7 9l4 3-4 3"
        fill="none"
        stroke="var(--mascot-icon-color)"
        strokeWidth="2.2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      {/* Block cursor */}
      <rect
        className="warp-cursor"
        x="13"
        y="13.4"
        width="4.5"
        height="2.2"
        rx="1"
        fill="var(--mascot-icon-color)"
      />
    </svg>
  );
}
