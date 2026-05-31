import type { Point } from "./config";

export type FocusResult = {
  focusPoint: Point;
  distancePx: number;
  side: "left" | "right";
};

export function calculateFocusPoint(
  origin: Point,
  mouse: Point,
  angleDeg: number,
): FocusResult {
  const dx = mouse.x - origin.x;
  const side: "left" | "right" = dx < 0 ? "left" : "right";

  const absDx = Math.abs(dx);
  const angle = (angleDeg * Math.PI) / 180;

  const dy = absDx * Math.tan(angle);

  const focusPoint: Point = {
    x: mouse.x,
    y: origin.y - dy,
  };

  const distancePx = absDx / Math.cos(angle);

  return { focusPoint, distancePx, side };
}
