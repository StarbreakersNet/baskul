import { CORAL, SUN, VIOLET, WHITE } from "@/utils/colors";

interface SceneFill {
  x: number;
  y: number;
  width: number;
  height: number;
  rx: number;
  fill: string;
}

interface ProjectScene {
  line: string;
  fills: SceneFill[];
}

/** Un dessin par paragraphe de l'histoire, dans un cadre de 520 sur 250. */
export const PROJECT_SCENES: ProjectScene[] = [
  {
    line: "M10 220H30V46Q30 30 46 30H114Q130 30 130 46V220H30H160V190Q160 180 170 180H270Q280 180 280 190V210Q280 220 270 220H170Q160 220 160 210V190V220H317C306 220 300 212 300 203V185C300 174 307 168 317 168C327 168 334 174 334 185V203C334 212 328 220 317 220H364L372 194V112Q372 100 384 100H486Q498 100 498 112V192H372L356 220H514L498 192",
    fills: [
      { x: 38, y: 38, width: 100, height: 190, rx: 16, fill: VIOLET },
      { x: 75, y: 61, width: 26, height: 26, rx: 13, fill: SUN },
      { x: 168, y: 188, width: 120, height: 40, rx: 10, fill: WHITE },
      { x: 308, y: 176, width: 34, height: 52, rx: 17, fill: WHITE },
      { x: 378, y: 108, width: 128, height: 92, rx: 12, fill: CORAL },
    ],
  },
  {
    line: "M10 220H90Q60 220 60 190V80Q60 50 90 50H200Q230 50 230 80V190Q230 220 200 220H90M108 172L145 92L182 172M122 146H168M262 134H330M308 110L332 134L308 158M372 186L424 74L476 186M391 148H457",
    fills: [{ x: 68, y: 58, width: 170, height: 170, rx: 30, fill: WHITE }],
  },
  {
    line: "M66 140V200Q66 220 90 220H130Q150 220 150 190V160Q150 133 180 133V106Q180 90 196 90H324Q340 90 340 106V160Q340 176 324 176H196Q180 176 180 160V133M340 133Q370 133 370 160V190Q370 220 392 220H432Q456 220 456 200V140M10 72Q10 60 22 60H108Q120 60 120 72V128Q120 140 108 140H22Q10 140 10 128ZM400 72Q400 60 412 60H498Q510 60 510 72V128Q510 140 498 140H412Q400 140 400 128Z",
    fills: [
      { x: 188, y: 98, width: 160, height: 86, rx: 16, fill: VIOLET },
      { x: 18, y: 68, width: 110, height: 80, rx: 12, fill: WHITE },
      { x: 408, y: 68, width: 110, height: 80, rx: 12, fill: CORAL },
    ],
  },
  {
    line: "M10 220H514M260 192H72Q50 192 50 170V72Q50 50 72 50H448Q470 50 470 72V170Q470 192 448 192H260V50M222 84L304 118L266 130L250 166Z",
    fills: [{ x: 268, y: 58, width: 210, height: 142, rx: 22, fill: VIOLET }],
  },
  {
    line: "M10 220H92L112 156H86Q60 156 60 130V56Q60 30 86 30H284Q310 30 310 56V130Q310 156 284 156H152L92 220H470L412 196H312Q290 196 290 174V132Q290 110 312 110H448Q470 110 470 132V174Q470 196 448 196H440L470 220H514M120 78H250M120 110H204",
    fills: [
      { x: 68, y: 38, width: 250, height: 126, rx: 26, fill: WHITE },
      { x: 298, y: 118, width: 180, height: 86, rx: 22, fill: CORAL },
    ],
  },
];
