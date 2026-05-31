export type Point = {
  x: number;
  y: number;
};

export type OverlayConfig = {
  angleDeg: number;
  multiplier: number;
  lineColor: string;
  activeLineColor: string;
  pointColor: string;
  lineWidth: number;
  showText: boolean;
};

export type ShowOverlayPayload = {
  origin: Point;
  config: OverlayConfig;
};

export type MeasurementPayload = {
  distance_px: number;
  press_ms: number;
};

export type UserConfigResponse = {
  multiplier: number;
  angleDeg: number;
  angleMin: number;
  angleMax: number;
  multiplierMin: number;
};

export const DEFAULT_CONFIG: OverlayConfig = {
  angleDeg: 30,
  multiplier: 1,
  lineColor: "rgba(255, 255, 255, 0.45)",
  activeLineColor: "rgba(0, 255, 180, 0.95)",
  pointColor: "rgba(255, 255, 255, 0.95)",
  lineWidth: 2,
  showText: true,
};
