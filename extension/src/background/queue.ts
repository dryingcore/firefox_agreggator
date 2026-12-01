/**
 * Serial job queue. Every browser event and UI action goes through it so the
 * core sees events in order and commands of one event finish before the next
 * event is handled. A failed job does not block the ones after it.
 */
export function createQueue() {
  let tail: Promise<unknown> = Promise.resolve();
  return function enqueue<T>(job: () => Promise<T>): Promise<T> {
    const run = tail.then(job, job);
    tail = run.catch(() => undefined);
    return run;
  };
}
