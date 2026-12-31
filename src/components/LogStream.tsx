export interface LogStreamProps {
  fullHeight?: boolean;
}

export function LogStream({ fullHeight: _fullHeight = false }: LogStreamProps) {
  return <section data-testid="log-stream-stub" />;
}
