import type { CSSProperties } from 'react';

/**
 * Raycom 品牌标识：三个互联节点（与 App 图标同源）。
 * 原来是"Oink"字形的描边动画；现在改成 Raycom 的标记 + 文字，
 * 只用 circle/line/text，不依赖 onboarding.css 里那套path描边动画。
 */
const NODES: Array<[number, number]> = [
  [32, 16],
  [12, 46],
  [52, 46],
];

export function WelcomeLogo({ leaving }: { leaving: boolean }) {
  const markStyle: CSSProperties = {
    opacity: leaving ? 0 : 1,
    transform: leaving ? 'scale(.92)' : 'scale(1)',
    transition: 'opacity .32s ease, transform .32s ease',
  };
  const wordStyle: CSSProperties = {
    ...markStyle,
    transitionDelay: leaving ? '0s' : '.08s',
  };

  return (
    <div className="ob-logo" data-leaving={leaving ? '' : undefined} role="img" aria-label="Raycom">
      <svg className="ob-logo__mark" viewBox="0 0 64 64" style={markStyle} aria-hidden>
        {NODES.map(([x1, y1], i) =>
          NODES.slice(i + 1).map(([x2, y2], j) => (
            <line
              key={`${i}-${j}`}
              x1={x1} y1={y1} x2={x2} y2={y2}
              stroke="var(--ok-accent, #4D6BFE)" strokeWidth={5} strokeLinecap="round"
            />
          )),
        )}
        {NODES.map(([x, y], i) => (
          <g key={i}>
            <circle cx={x} cy={y} r={11} fill="var(--ok-accent, #4D6BFE)" />
            <circle cx={x} cy={y} r={4} fill="#fff" opacity={0.9} />
          </g>
        ))}
      </svg>
      <svg className="ob-logo__word" viewBox="0 0 260 56" style={wordStyle} aria-hidden>
        <text
          x="130" y="40" textAnchor="middle"
          fill="var(--ink, #1B1E28)"
          fontSize="44" fontWeight="700" letterSpacing="2"
          fontFamily="-apple-system, BlinkMacSystemFont, 'Segoe UI', 'PingFang SC', sans-serif"
        >
          Raycom
        </text>
      </svg>
    </div>
  );
}
