import { expect, test } from "vitest";
import { createQueue } from "./queue";

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

test("queue runs jobs serially even when the first is slow", async () => {
  const enqueue = createQueue();
  const log: string[] = [];
  const a = enqueue(async () => {
    log.push("a-start");
    await sleep(20);
    log.push("a-end");
  });
  const b = enqueue(async () => {
    log.push("b-start");
    log.push("b-end");
    return 42;
  });
  await Promise.all([a, b]);
  expect(log).toEqual(["a-start", "a-end", "b-start", "b-end"]);
  expect(await b).toBe(42);
});

test("queue continues after a rejected job", async () => {
  const enqueue = createQueue();
  const failed = enqueue(async () => {
    throw new Error("boom");
  });
  await expect(failed).rejects.toThrow("boom");
  await expect(enqueue(async () => "ok")).resolves.toBe("ok");
});
