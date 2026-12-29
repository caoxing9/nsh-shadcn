import { expect, test } from "nsh/test";

import { openBlock } from "./open-block";

const openTable = async () => {
  const app = await openBlock("dashboard-01");
  await app.scroll("page", 2000);
  return app;
};

const FIRST_HEADERS = ["Cover page", "Table of contents", "Executive summary", "Technical approach"];

const topOf = (app: any, header: string) => app.layout(`role:button[${header}]`)!.y;

const headersInOrder = (app: any) => [...FIRST_HEADERS].sort((a, b) => topOf(app, a) - topOf(app, b));

test("dashboard-01: the trigger slides the sidebar out", async () => {
  const app = await openBlock("dashboard-01");
  const revenue = app.layout("text:Total Revenue")!.x;
  await app.press("role:button[Toggle Sidebar]");
  await app.waitUntil(() => app.layout("text:Total Revenue")!.x < revenue - 200);
});

test("dashboard-01: the range changes the days of the chart", async () => {
  const app = await openBlock("dashboard-01");
  await app.scroll("page", 200);
  expect(app.shows("text:Apr 4")).toBe(true);
  await app.press("text:Last 7 days");
  expect(app.shows("text:Apr 4")).toBe(false);
  expect(app.shows("text:Jun 24")).toBe(true);
  expect(app.shows("text:Jun 30")).toBe(true);
});

test("dashboard-01: a document's action opens its menu", async () => {
  const app = await openBlock("dashboard-01");
  await app.hover("text:Data Library");
  await app.press("label:More >> nth=0");
  await app.waitFor("text:Share");
  expect(app.texts()).toContain("Delete");
});

test("dashboard-01: rows are selected one by one and all at once", async () => {
  const app = await openTable();
  await app.press("role:checkbox[Select row] >> nth=1");
  expect(app.shows("text:1 of 68 row(s) selected.")).toBe(true);
  await app.press("role:checkbox[Select all]");
  expect(app.shows("text:10 of 68 row(s) selected.")).toBe(true);
  await app.press("role:checkbox[Select all]");
  expect(app.shows("text:0 of 68 row(s) selected.")).toBe(true);
});

test("dashboard-01: the pages turn", async () => {
  const app = await openTable();
  expect(app.enabled("role:button[Go to previous page]")).toBe(false);
  await app.press("role:button[Go to next page]");
  expect(app.shows("text:Page 2 of 7")).toBe(true);
  expect(app.shows("role:button[Cover page]")).toBe(false);
  await app.press("role:button[Go to last page]");
  expect(app.shows("text:Page 7 of 7")).toBe(true);
  expect(app.enabled("role:button[Go to next page]")).toBe(false);
  await app.press("role:button[Go to first page]");
  expect(app.shows("role:button[Cover page]")).toBe(true);
});

test("dashboard-01: a page takes more rows", async () => {
  const app = await openTable();
  await app.press("label:Rows per page");
  await app.press("text:50");
  await app.waitFor("text:Page 1 of 2");
});

test("dashboard-01: a column hides", async () => {
  const app = await openTable();
  expect(app.shows("text:Section Type")).toBe(true);
  await app.press("text:Customize Columns");
  await app.press("text:Type");
  expect(app.texts()).not.toContain("Section Type");
});

test("dashboard-01: a row dragged by its grip lands two rows below", async () => {
  const app = await openTable();
  expect(headersInOrder(app)).toEqual(FIRST_HEADERS);
  await app.drag("role:button[Drag to reorder] >> nth=0", { x: 0, y: 106 });
  expect(headersInOrder(app)).toEqual([
    "Table of contents",
    "Executive summary",
    "Cover page",
    "Technical approach",
  ]);
});

test("dashboard-01: a header opens its section in a drawer", async () => {
  const app = await openTable();
  await app.press("role:button[Cover page]");
  await app.waitFor("text:Submit");
  expect(app.value("label:Header")).toBe("Cover page");
  await app.press("role:button[Done]");
  await app.waitFor("text:Submit", { state: "gone" });
});

test("dashboard-01: a target is saved on Enter", async () => {
  const app = await openTable();
  await app.submit("label:Target >> nth=0");
  await app.waitFor("text:Saving Cover page");
  await app.waitFor("text:Saving Cover page", { state: "gone" });
});

test("dashboard-01: the tabs switch the view", async () => {
  const app = await openTable();
  await app.press("text:Key Personnel");
  expect(app.shows("text:Customize Columns")).toBe(true);
  expect(app.shows("role:button[Cover page]")).toBe(false);
  await app.press("text:Outline");
  expect(app.shows("role:button[Cover page]")).toBe(true);
});
