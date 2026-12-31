import { describe, expect, test } from "bun:test";
import { getClickCoordinates, isValidCoordinate } from "./coordinates";

/**
 * getBoundingClientRect() と枠線の太さの最小限のモックを持つCanvas要素を作成
 * Create a minimal canvas-like object with a stubbed getBoundingClientRect() and border widths
 */
function createCanvasStub(
  rect: Partial<DOMRect>,
  border: { left: number; top: number } = { left: 0, top: 0 }
): HTMLCanvasElement {
  return {
    getBoundingClientRect: () => rect as DOMRect,
    clientLeft: border.left,
    clientTop: border.top,
  } as unknown as HTMLCanvasElement;
}

function createMouseEvent(clientX: number, clientY: number): MouseEvent {
  return { clientX, clientY } as MouseEvent;
}

describe("getClickCoordinates", () => {
  test("キャンバス左上を基準にセルサイズで割った座標を返す", () => {
    const canvas = createCanvasStub({ left: 0, top: 0 });
    const event = createMouseEvent(25, 35);
    expect(getClickCoordinates(canvas, event, 10)).toEqual({ row: 3, col: 2 });
  });

  test("キャンバスのオフセット(left/top)を考慮する", () => {
    const canvas = createCanvasStub({ left: 100, top: 50 });
    const event = createMouseEvent(120, 65);
    expect(getClickCoordinates(canvas, event, 10)).toEqual({ row: 1, col: 2 });
  });

  test("セルの境界上はそのセルの座標として切り下げる", () => {
    const canvas = createCanvasStub({ left: 0, top: 0 });
    const event = createMouseEvent(20, 10);
    expect(getClickCoordinates(canvas, event, 10)).toEqual({ row: 1, col: 2 });
  });

  test("枠線の太さを左右・上下それぞれ差し引く", () => {
    const canvas = createCanvasStub({ left: 100, top: 50 }, { left: 2, top: 5 });
    // 枠線の内側を原点とした (19.5, 9.5)。左と上の太さを取り違えると別のセルになる
    const event = createMouseEvent(100 + 2 + 19.5, 50 + 5 + 9.5);
    expect(getClickCoordinates(canvas, event, 10)).toEqual({ row: 0, col: 1 });
  });

  test("枠線があっても、セル内のどこを押しても同じセルになる", () => {
    const canvas = createCanvasStub({ left: 100, top: 50 }, { left: 2, top: 2 });
    for (let dy = 0.5; dy < 10; dy++) {
      for (let dx = 0.5; dx < 10; dx++) {
        const event = createMouseEvent(100 + 2 + 100 + dx, 50 + 2 + 100 + dy);
        expect(getClickCoordinates(canvas, event, 10)).toEqual({ row: 10, col: 10 });
      }
    }
  });

  test("枠線の上は、フィールドの範囲外の座標になる", () => {
    const canvas = createCanvasStub({ left: 100, top: 50 }, { left: 2, top: 2 });
    const event = createMouseEvent(101, 51);
    expect(getClickCoordinates(canvas, event, 10)).toEqual({ row: -1, col: -1 });
  });
});

describe("isValidCoordinate", () => {
  test("フィールド範囲内の座標はtrue", () => {
    expect(isValidCoordinate({ row: 0, col: 0 }, 10, 10)).toBe(true);
    expect(isValidCoordinate({ row: 9, col: 9 }, 10, 10)).toBe(true);
  });

  test("負の座標はfalse", () => {
    expect(isValidCoordinate({ row: -1, col: 0 }, 10, 10)).toBe(false);
    expect(isValidCoordinate({ row: 0, col: -1 }, 10, 10)).toBe(false);
  });

  test("フィールドの幅・高さと同じ値(範囲外)はfalse", () => {
    expect(isValidCoordinate({ row: 10, col: 0 }, 10, 10)).toBe(false);
    expect(isValidCoordinate({ row: 0, col: 10 }, 10, 10)).toBe(false);
  });
});
