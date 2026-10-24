import { clock, draw, frameLoop, init, surface } from 'vgpu';

import shader from './terrain.wgsl';

// Keep in sync with the camera constants in terrain.wgsl.
const CAMERA_Y = 2.6;
const PITCH = 0.2;
const FOCAL = 1.6;
const GROUND_Y = 0.5;

const COLUMNS = 420;
const ROWS = 260;
const INTRO_SECONDS = 2.4;

/**
 * Renders the welcome terrain into the canvas until the returned function is called.
 * Rejects when the browser has no WebGPU, so the caller can keep its fallback.
 */
export async function renderTerrain(canvas: HTMLCanvasElement): Promise<() => void> {
    const gpu = await init();
    const output = surface(gpu, canvas, { dpr: [1, 2], clearColor: [0, 0, 0, 0] });
    const terrain = draw(gpu, {
        shader,
        vertices: 6,
        instances: COLUMNS * ROWS,
        blend: { color: { src: 'one', dst: 'one-minus-src-alpha' }, alpha: { src: 'one', dst: 'one-minus-src-alpha' } },
    });
    await terrain.compile(output);

    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const pointer = { target: [0, 0], current: [0, 0], lift: 0, hovering: false };

    const move = (event: PointerEvent) => {
        const rect = canvas.getBoundingClientRect();
        const x = ((event.clientX - rect.left) / rect.width) * 2 - 1;
        const y = 1 - ((event.clientY - rect.top) / rect.height) * 2;
        const ground = pointOnGround(x, y, rect.width / rect.height);
        pointer.hovering = ground !== undefined;
        if (ground) pointer.target = ground;
    };
    const leave = () => (pointer.hovering = false);
    window.addEventListener('pointermove', move);
    document.addEventListener('pointerleave', leave);

    const time = clock(gpu);
    frameLoop(gpu, (frame) => {
        const ease = 1 - Math.exp(-time.deltaTime * 6);
        pointer.current[0] += (pointer.target[0] - pointer.current[0]) * ease;
        pointer.current[1] += (pointer.target[1] - pointer.current[1]) * ease;
        pointer.lift += ((pointer.hovering ? 1 : 0) - pointer.lift) * ease * 0.5;

        const intro = reducedMotion ? 1 : 1 - (1 - Math.min(1, time.time / INTRO_SECONDS)) ** 3;
        terrain.set({
            params: {
                resolution: output.size,
                pointer: pointer.current,
                time: reducedMotion ? 0 : time.time,
                intro,
                lift: pointer.lift,
                pixelRatio: output.dpr,
                aspect: output.size[0] / output.size[1],
                columns: COLUMNS,
                rows: ROWS,
                pad: 0,
            },
        });
        frame.pass(output, terrain);
    });

    return () => {
        window.removeEventListener('pointermove', move);
        document.removeEventListener('pointerleave', leave);
        gpu.dispose();
    };
}

/** Casts a ray from the camera through a point in normalized device coordinates onto the ground plane. */
function pointOnGround(x: number, y: number, aspect: number): [number, number] | undefined {
    const right = (x * aspect) / FOCAL;
    const up = y / FOCAL;
    const down = up * Math.cos(PITCH) - Math.sin(PITCH);
    if (down >= 0) return undefined;

    const distance = (GROUND_Y - CAMERA_Y) / down;
    return [right * distance, (Math.cos(PITCH) + up * Math.sin(PITCH)) * distance];
}
