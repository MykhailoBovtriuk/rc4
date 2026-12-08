export function ConnectedScreen(props: { agentName: string | null; onLouder: () => void }) {
  return (
    <main>
      <h1 data-testid="status">Connected</h1>
      {props.agentName && <p>{props.agentName}</p>}
      <button type="button" onClick={props.onLouder}>
        Louder
      </button>
    </main>
  );
}
