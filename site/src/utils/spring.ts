export class Spring {
  value: number;
  target: number;
  speed = 0;
  private readonly stiffness: number;
  private readonly damping: number;

  constructor(value: number, stiffness: number, damping: number) {
    this.value = value;
    this.target = value;
    this.stiffness = stiffness;
    this.damping = damping;
  }

  /** Avec des animations réduites, il arrive tout de suite. */
  step(seconds: number, isReduced = false) {
    if (isReduced) {
      this.value = this.target;
      this.speed = 0;
    } else {
      const pull = (this.target - this.value) * this.stiffness - this.speed * this.damping;
      this.speed += pull * seconds;
      this.value += this.speed * seconds;
    }
    return this.value;
  }
}
