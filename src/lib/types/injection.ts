export interface InjectionContext {
  app: HTMLDivElement;
}

export type Injection = (context: InjectionContext) => void | Promise<void>;

export interface LoadedInjection {
  path: string;
  run: Injection;
}
