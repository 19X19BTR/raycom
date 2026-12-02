/**
 * Raycom 品牌标识（logo + 字标）。
 *
 * 标记：三个互联节点（与 App 图标同源）。
 * 字标：几何无衬线大写，笔画统一，圆头圆角——不依赖系统字体，
 *       保证 macOS / Windows 渲染完全一致。
 *
 * 视口 320×96：标记占据 (4,12)..(76,84)，字标从 96 起，cap height 40（y 28..68），
 * 每字宽 28、间距 10。
 */
import type { CSSProperties } from 'react';

const STROKE = 8.5;

function glyphs(): Array<{ d: string; hole?: { cx: number; cy: number; r: number } }> {
    return [
        // R
        { d: 'M0 40 V0 H14 A10.5 10.5 0 0 1 14 21 H0 M15 21 L28 40' },
        // A
        { d: 'M0 40 L14 0 L28 40 M5 24 H23' },
        // Y
        { d: 'M0 0 L14 20 L28 0 M14 20 V40' },
        // C
        { d: 'M24.5 8 A13 13 0 1 0 24.5 32' },
        // O
        { d: '', hole: { cx: 14, cy: 20, r: 13 } },
        // M
        { d: 'M0 40 V0 L14 24 L28 0 V40' },
    ];
}

export function Wordmark({ className = 'brand-word' }: { className?: string }) {
    return (
        <g className={className} fill="none" strokeWidth={STROKE} strokeLinecap="round" strokeLinejoin="round">
            {glyphs().map((glyph, index) => (
                <g key={index} transform={`translate(${100 + index * 40} 28)`}>
                    {glyph.hole
                        ? <circle cx={glyph.hole.cx} cy={glyph.hole.cy} r={glyph.hole.r} />
                        : <path d={glyph.d} />}
                </g>
            ))}
        </g>
    );
}

/** 三节点标记：给定左上角与缩放，节点半径 15、连线 9（与图标同一套比例）。 */
export function Mark({ className = 'brand-mark', originX = 4, originY = 13, scale = 1 }: {
    className?: string;
    originX?: number;
    originY?: number;
    scale?: number;
}) {
    const nodes = [{ x: 36, y: 15 }, { x: 11, y: 57 }, { x: 61, y: 57 }];
    const r = 15;
    return (
        <g className={className} transform={`translate(${originX} ${originY}) scale(${scale})`}>
            <g fill="none" strokeWidth={9} strokeLinecap="round">
                <line x1={nodes[0].x} y1={nodes[0].y} x2={nodes[1].x} y2={nodes[1].y} />
                <line x1={nodes[0].x} y1={nodes[0].y} x2={nodes[2].x} y2={nodes[2].y} />
                <line x1={nodes[1].x} y1={nodes[1].y} x2={nodes[2].x} y2={nodes[2].y} />
            </g>
            <g stroke="none">
                {nodes.map((node, index) => <circle key={index} cx={node.x} cy={node.y} r={r} />)}
            </g>
            <g className="brand-mark-hole" stroke="none">
                {nodes.map((node, index) => <circle key={index} cx={node.x} cy={node.y} r={r * 0.36} />)}
            </g>
        </g>
    );
}

/** 窗口标题栏用的完整标识。 */
export function Lockup({ className = 'win__lockup' }: { className?: string }) {
    return (
        <svg className={className} viewBox="0 0 336 96" role="img" aria-label="Raycom">
            <Mark className="brand-mark brand-mark-accent" />
            <Wordmark className="brand-word brand-word-ink" />
        </svg>
    );
}

/** 独立标记（方形）。 */
export function MarkOnly({ className = 'brand-mark-only', size = 80, style }: { className?: string; size?: number; style?: CSSProperties }) {
    return (
        <svg className={className} width={size} height={size} viewBox="0 0 72 72" role="img" aria-label="Raycom" style={style}>
            <Mark className="brand-mark brand-mark-accent" originX={0} originY={0} scale={1} />
        </svg>
    );
}
