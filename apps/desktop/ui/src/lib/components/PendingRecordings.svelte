<script lang="ts">
  import { tick } from "svelte";
  import Icon from "../kit/Icon.svelte";
  import Button from "../kit/Button.svelte";
  import { api } from "../api";
  import type { PendingRecording } from "../api";
  import { app } from "../state.svelte";
  import { toast } from "../toast.svelte";
  import { t } from "../i18n/index.svelte";
  import { dayHeading, durLabel, hhmm } from "../format";

  /** Recordings whose save failed (or that a crash cut short): the audio is intact and can be rebuilt or thrown away. */
  let list = $state<PendingRecording[]>([]);
  let busy = $state<string | null>(null);
  let confirming = $state<string | null>(null);
  let confirmActs = $state<HTMLElement>();

  let seq = 0;
  async function load() {
    const mine = ++seq;
    try { const r = await api.listRecoveries(); if (mine === seq) list = r; } catch { /* the card is an extra: stay quiet if the list can't be read */ }
  }
  // On mount and whenever something changed (status events, recorder stop, a recovery finished).
  $effect(() => { app.rev; load(); });

  const when = (r: PendingRecording) => `${dayHeading(r.startedAt)}, ${hhmm(r.startedAt)}`;
  const length = (r: PendingRecording) => durLabel(Math.max(1, Math.round(r.audioMs / 60000)));

  async function recover(r: PendingRecording) {
    if (busy) return;
    busy = r.id;
    try {
      await api.recoverRecording(r.id);
      toast(t("Восстанавливаю «{title}» — встреча появится в списке", { title: r.title }));
    } catch (e) { toast.error(e); }
    busy = null;
    app.rev++;
  }
  async function askDiscard(r: PendingRecording) {
    confirming = r.id;
    await tick();
    confirmActs?.querySelector<HTMLElement>("button")?.focus();
  }
  async function discard(r: PendingRecording) {
    if (busy) return;
    busy = r.id;
    try {
      await api.discardRecording(r.id);
      toast(t("Запись удалена"));
    } catch (e) { toast.error(e); }
    busy = null;
    confirming = null;
    app.rev++;
  }
</script>

{#if list.length > 0}
  <section class="pend" aria-labelledby="pend-h">
    <div class="head">
      <span id="pend-h" class="day">{t("Незавершённые записи")}</span>
      <span class="why">{t("Запись не сохранилась в библиотеку — аудио цело")}</span>
    </div>
    <div class="card">
      {#each list as r (r.id)}
        <div class="row" role="group" aria-label={r.title}>
          <span aria-hidden="true" class="ic"><Icon name="warn" size={15} /></span>
          <span class="info">
            <span class="yc-ellipsis title">{r.title}</span>
            {#if confirming === r.id}
              <span class="sub danger">{t("Аудио удалится насовсем — вернуть нельзя")}</span>
            {:else}
              <span class="yc-ellipsis sub">{when(r)} · {length(r)}</span>
            {/if}
          </span>
          {#if confirming === r.id}
            <span class="acts" bind:this={confirmActs}>
              <Button variant="ghost" size="sm" disabled={busy === r.id} onclick={() => (confirming = null)}>{t("Отмена")}</Button>
              <Button variant="danger" size="sm" disabled={busy === r.id} onclick={() => discard(r)}>{t("Удалить навсегда")}</Button>
            </span>
          {:else}
            <span class="acts">
              <Button variant="primary" size="sm" disabled={busy === r.id} onclick={() => recover(r)}>{t("Восстановить")}</Button>
              <Button variant="ghostDanger" size="sm" disabled={busy === r.id} onclick={() => askDiscard(r)}>{t("Удалить")}</Button>
            </span>
          {/if}
        </div>
      {/each}
    </div>
  </section>
{/if}

<style>
  .pend { display: flex; flex-direction: column; gap: 6px; margin-bottom: 10px; }
  .head { display: flex; flex-direction: column; gap: 2px; padding: 4px 4px 2px; }
  .day { font-size: 12px; font-weight: 600; color: var(--text); }
  .why { font-size: 12.5px; color: var(--muted); }
  .card { border: 1px solid var(--warning-line); border-radius: 16px; background: var(--surface); overflow: hidden; }
  .row { display: flex; align-items: center; gap: 12px; padding: 11px 12px 11px 14px; }
  .row + .row { border-top: 1px solid var(--border); }
  .ic { flex: none; display: inline-flex; color: var(--warning-text); }
  .info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .title { font-size: 15px; font-weight: 700; }
  .sub { font-size: 13px; color: var(--muted); }
  .sub.danger { color: var(--danger-text); }
  .acts { flex: none; display: flex; align-items: center; gap: 4px; }
</style>
