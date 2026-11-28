// The title card over the slowly turning world. Port of `Title` in procedural-rpg src/ui/screens.tsx (MIT,
// THIRD_PARTY_NOTICES.md), without the hero list: the demo has one hero. Enter also begins (world-input.ts).
export function Title({ onBegin }: { onBegin: () => void }) {
  return (
    <div id="title">
      <div class="title-card">
        <h1>Brushwild</h1>
        <p class="tag">An open world drawn in pen and pencil</p>
        <div class="title-actions">
          <button type="button" class="primary" onClick={onBegin}>
            Begin
          </button>
        </div>
        <p class="keys">
          Click to move and fight &nbsp;·&nbsp; WASD to walk &nbsp;·&nbsp; 1–4 skills &nbsp;·&nbsp; drag right mouse to
          turn the view
        </p>
      </div>
    </div>
  );
}
