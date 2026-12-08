import type { InjectionContext } from "../../src/lib";

export default function inject({ app }: InjectionContext): void {
  app.dataset.exampleInjection = "loaded";
}
