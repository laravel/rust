import { Head } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

interface Props {
    laravelVersion: string;
}

const docs = 'https://github.com/laravel/omega-framework/tree/main/docs';

export default function Welcome({ laravelVersion }: Props) {
    return (
        <>
            <Head title="Welcome" />
            <div className="relative flex min-h-screen flex-col items-center overflow-hidden bg-white px-4 py-4 text-[#1b1b18] sm:px-6 md:justify-center md:py-0">
                <Terrain />

                <main className="relative grid w-full max-w-3xl gap-6 rounded-sm bg-white/95 p-7 shadow-[0_1px_2px_rgba(27,27,24,0.04),0_12px_40px_-12px_rgba(27,27,24,0.12)] ring-1 ring-[#1b1b18]/5 backdrop-blur-xl opacity-100 transition-all duration-1000 motion-safe:starting:translate-y-2 starting:opacity-0 sm:p-8 md:mb-[4vh] md:grid-cols-2 md:gap-10">
                    <div className="flex flex-col">
                        <h1>
                            <img src={laravel} alt="Laravel" className="h-8 w-auto sm:h-9" />
                        </h1>

                        <h2 className="mt-8 text-sm font-medium">Let's get started</h2>
                        <p className="mt-1 text-[13px] leading-relaxed text-[#706f6c]">
                            Laravel is built for crafting applications alongside AI agents. Teach yours the framework,
                            then build:
                        </p>

                        <ol className="mt-5 text-[13px]">
                            <Step>
                                Run <Code>cargo run -- skills:install</Code>
                            </Step>
                            <Step>Ask your agent to build your first page</Step>
                            <Step last>
                                Read the <ExternalLink href={docs}>Documentation</ExternalLink>
                            </Step>
                        </ol>

                        <div className="mt-6">
                            <a
                                href="https://cloud.laravel.com"
                                target="_blank"
                                className="inline-block rounded-sm bg-[#1b1b18] px-4 py-2 text-[13px] font-medium text-white transition hover:bg-black"
                            >
                                Deploy on Laravel Cloud
                            </a>
                        </div>

                        <p className="mt-6 flex items-center gap-3 text-xs text-[#706f6c]">
                            Laravel Omega v{laravelVersion}
                            <ExternalLink href="https://github.com/laravel/omega-framework">
                                View on GitHub
                            </ExternalLink>
                        </p>
                    </div>

                    <div className="flex items-center border-t border-[#1b1b18]/8 pt-10 md:border-t-0 md:border-l md:pt-0 md:pl-10">
                        <figure className="relative">
                            <span
                                aria-hidden
                                className="absolute -top-7 -left-1 font-serif text-7xl leading-none text-[#f53003]/20 select-none"
                            >
                                &ldquo;
                            </span>
                            <blockquote className="relative font-serif text-2xl leading-tight text-balance text-[#1b1b18] italic md:text-[28px]">
                                Every great thing was once just an idea someone cared enough to finish.
                            </blockquote>
                            <p className="mt-4 text-[13px] leading-relaxed text-[#706f6c]">
                                Laravel began as one, over a decade ago. The story continues with you, so go make
                                something&nbsp;
                                <span className="text-[#f53003]">wonderful</span>.
                            </p>
                        </figure>
                    </div>
                </main>
            </div>
        </>
    );
}

/** Draws the WebGPU terrain, keeping the sky image for browsers without WebGPU. */
function Terrain() {
    const canvas = useRef<HTMLCanvasElement>(null);
    const [rendering, setRendering] = useState(false);

    useEffect(() => {
        let stop: (() => void) | undefined;
        let cancelled = false;

        import('../welcome/terrain')
            .then(({ renderTerrain }) => renderTerrain(canvas.current!))
            .then((dispose) => {
                if (cancelled) return dispose();
                stop = dispose;
                setRendering(true);
            })
            .catch(() => undefined);

        return () => {
            cancelled = true;
            stop?.();
        };
    }, []);

    return (
        <>
            {!rendering && (
                <div
                    className="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
                    style={{ backgroundImage: `url(${sky})` }}
                />
            )}
            <canvas ref={canvas} aria-hidden className="pointer-events-none absolute inset-0 size-full" />
        </>
    );
}

function Step({ children, last = false }: { children: ReactNode; last?: boolean }) {
    return (
        <li className="relative flex items-start gap-3 py-1.5 leading-5">
            {/* Runs from this step's dot to the next one's, however many lines the step wraps to. */}
            {!last && <span className="absolute top-[16px] left-[7px] h-full w-px bg-[#1b1b18]/10" />}
            <span className="relative mt-[2.5px] flex size-[15px] shrink-0 items-center justify-center rounded-full border border-[#1b1b18]/10 bg-white shadow-[0_1px_2px_rgba(27,27,24,0.06)]">
                <span className="size-[5px] rounded-full bg-[#1b1b18]/15" />
            </span>
            <span>{children}</span>
        </li>
    );
}

function Code({ children }: { children: ReactNode }) {
    return (
        <code className="rounded-sm bg-[#1b1b18]/5 px-1 py-0.5 font-mono whitespace-nowrap text-[12px] text-[#1b1b18]">
            {children}
        </code>
    );
}

function ExternalLink({ href, children }: { href: string; children: ReactNode }) {
    return (
        <a
            href={href}
            target="_blank"
            className="inline-flex items-center gap-1 font-medium text-[#f53003] underline decoration-[#f53003]/30 underline-offset-4 transition hover:decoration-[#f53003]"
        >
            {children}
            <svg viewBox="0 0 10 11" fill="none" className="size-2.5" aria-hidden>
                <path d="M7.7 1.7L1.3 8.1M7.7 1.7H2.7M7.7 1.7V6.7" stroke="currentColor" strokeLinecap="square" />
            </svg>
        </a>
    );
}
