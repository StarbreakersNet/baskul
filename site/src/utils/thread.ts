export interface ThreadMark {
  x: number;
  top: number;
  middle: number;
}

const CORNER = 34;
/** Distance entre le haut d'une section et la traversée de la page */
const CROSSING = 44;

/** Traverse la page en arrondissant les deux virages. */
function crossingPath(fromX: number, toX: number, y: number) {
  const corner = toX > fromX ? CORNER : -CORNER;
  return (
    `V${y - CORNER}Q${fromX} ${y} ${fromX + corner} ${y}` +
    `H${toX - corner}Q${toX} ${y} ${toX} ${y + CORNER}`
  );
}

/** La ligne qui descend la page, dans la marge que choisit chaque section. */
export function threadPath(marks: ThreadMark[], startX: number, endY: number) {
  let x = startX;
  let path = `M${startX} -60`;
  for (const mark of marks) {
    if (mark.x !== x) {
      path += crossingPath(x, mark.x, mark.top + CROSSING);
      x = mark.x;
    }
    path += `V${mark.middle}`;
  }
  return `${path}V${endY}`;
}
