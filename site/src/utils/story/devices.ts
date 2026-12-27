import { clamp, ease, mix } from "@/utils/math";
import { CHAPTER } from "@/utils/story/chapters";
import { placeOf, transformOf, type StageLayout } from "@/utils/story/layout";

type Position = [x: number, y: number];

interface Pose {
  x: number;
  y: number;
  scale: number;
}

interface Device {
  isMouse: boolean;
  /** Place sur le bureau, en part de la scène, puis sur un petit écran */
  spot: Position;
  smallSpot: Position;
  rotation: number;
  /** Rotation en tombant : seuls les deux qu'on ne garde pas tombent */
  fall: number;
  /** Où son câble rejoint la pelote */
  plug: Position;
}

const DEVICES: Device[] = [
  {
    isMouse: false,
    spot: [-0.335, -0.16],
    smallSpot: [-0.33, -0.3],
    rotation: -7,
    fall: 0,
    plug: [-175, -40],
  },
  {
    isMouse: true,
    spot: [-0.29, 0.3],
    smallSpot: [0.34, -0.36],
    rotation: 9,
    fall: 0,
    plug: [-120, 95],
  },
  {
    isMouse: false,
    spot: [0.36, -0.27],
    smallSpot: [0.27, 0.4],
    rotation: 8,
    fall: 70,
    plug: [120, -110],
  },
  {
    isMouse: true,
    spot: [0.33, 0.3],
    smallSpot: [-0.36, 0.36],
    rotation: -10,
    fall: -90,
    plug: [130, 90],
  },
];

const KEPT_COUNT = 2;

function startOf(device: Device, layout: StageLayout): Pose {
  const { x, y, scale } = placeOf(CHAPTER.tangle, layout);
  const { top, bottom } = layout.gaps[CHAPTER.tangle];
  const [spotX, spotY] = layout.isSmall ? device.smallSpot : device.spot;
  return {
    x: x + spotX * layout.width,
    y: y + spotY * (bottom - top),
    scale: layout.isSmall ? 0.5 : Math.min(1.05, scale * 1.05),
  };
}

/** Le clavier et la souris qu'on garde grandissent, puis se rangent sous les écrans. */
function keptPosesOf(index: number, nudge: number, layout: StageLayout): Pose[] {
  const kept = placeOf(CHAPTER.keep, layout);
  const [keptX, keptScale] = index ? [253 + nudge, 2.3] : [-102, 2.39];
  const underScreens = [CHAPTER.here, CHAPTER.there].map(chapter => {
    const { x, y, scale } = placeOf(chapter, layout);
    return { x: x + (index ? 118 : -46) * scale, y: y + 199 * scale, scale: 0.86 * scale };
  });
  return [
    startOf(DEVICES[index], layout),
    {
      x: kept.x + keptX * kept.scale,
      y: kept.y + 13 * kept.scale,
      scale: keptScale * kept.scale,
    },
    ...underScreens,
  ];
}

function hopAt(progress: number, chapter: number) {
  return ease(clamp((progress - chapter - 0.25) / 0.5));
}

function keptPoseAt(index: number, progress: number, nudge: number, layout: StageLayout): Pose {
  const poses = keptPosesOf(index, nudge, layout);
  const from = Math.min(CHAPTER.here, Math.floor(progress));
  const amount = hopAt(progress, from);
  return {
    x: mix(poses[from].x, poses[from + 1].x, amount),
    y: mix(poses[from].y, poses[from + 1].y, amount),
    scale: mix(poses[from].scale, poses[from + 1].scale, amount),
  };
}

function poseAt(index: number, progress: number, nudge: number, layout: StageLayout) {
  if (index < KEPT_COUNT) {
    return keptPoseAt(index, progress, nudge, layout);
  }
  const start = startOf(DEVICES[index], layout);
  return { ...start, y: start.y + dropAt(progress) * dropAt(progress) * layout.height * 1.5 };
}

function dropAt(progress: number) {
  return clamp((progress - 0.06) / 0.4);
}

export function devicesOf(progress: number, time: number, nudge: number, layout: StageLayout) {
  return DEVICES.map(({ isMouse, rotation, fall }, index) => {
    const isKept = index < KEPT_COUNT;
    const { x, y, scale } = poseAt(index, progress, nudge, layout);
    const sway = rotation + Math.sin(time * 0.9 + index * 2) * 1.6;
    const angle = isKept ? sway * (1 - hopAt(progress, 0)) : sway + dropAt(progress) * fall;
    return {
      isMouse,
      transform: transformOf(x, y, scale, angle),
      opacity: isKept ? clamp((3.42 - progress) / 0.12) : 1 - clamp((progress - 0.5) / 0.1),
    };
  });
}

export function cablesOf(progress: number, nudge: number, layout: StageLayout) {
  const tangle = placeOf(CHAPTER.tangle, layout);
  return DEVICES.map(({ isMouse, plug }, index) => {
    const { x, y } = poseAt(index, progress, nudge, layout);
    const { scale } = startOf(DEVICES[index], layout);
    const plugX = tangle.x + plug[0] * tangle.scale * 0.7;
    const plugY = tangle.y + plug[1] * tangle.scale * 0.7;
    const side = x < tangle.x ? 1 : -1;
    const startX = isMouse ? x : x + side * 92 * scale;
    const startY = isMouse ? y - 36 * scale : y;
    const firstX = isMouse ? startX : startX + side * 70 * scale;
    const firstY = isMouse ? startY - 50 * scale : startY;
    return `M${startX} ${startY}C${firstX} ${firstY} ${mix(plugX, startX, 0.45)} ${plugY} ${plugX} ${plugY}`;
  });
}
