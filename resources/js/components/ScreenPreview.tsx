import { Button, Callout, Heading, Modal, Radio, Select, Text } from '@fluxui-dev/react';
import { ArrowsPointingOutIcon, ExclamationTriangleIcon } from '@heroicons/react/24/outline';
import { useEffect, useRef, useState } from 'react';
import { postJson } from '@/lib/http';
import type { ModelOption, PaletteOption } from '@/types/device';

interface Props {
    screenId: number;
    /** Changes whenever the screen is saved or its data fetched, so the preview renders again. */
    version: string;
    models: ModelOption[];
    palettes: PaletteOption[];
}

type Format = 'html' | 'image';

interface Rendered {
    format: Format;
    content: string;
}

/** The image a device of the chosen model receives for the screen. */
export default function ScreenPreview({ screenId, version, models, palettes }: Props) {
    const [modelName, setModelName] = useState(
        models.find((model) => model.name === 'og_plus')?.name ?? models[0].name,
    );
    const model = models.find((option) => option.name === modelName) ?? models[0];
    const [paletteId, setPaletteId] = useState(model.default_palette_id ?? model.palette_ids[0]);
    const [format, setFormat] = useState<Format>('html');
    const [rendered, setRendered] = useState<Rendered | null>(null);
    const [loading, setLoading] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [available, setAvailable] = useState(0);
    const box = useRef<HTMLDivElement>(null);

    useEffect(() => {
        const element = box.current;
        if (!element) {
            return;
        }
        const observer = new ResizeObserver(([entry]) => setAvailable(entry.contentRect.width));
        observer.observe(element);

        return () => observer.disconnect();
    }, []);

    const scale = cleanScale((available - 2) / model.width);
    // The HTML preview is the browser's rendering, in full color: show it in gray, as the panel would.
    const grayscale = !palettes.find((palette) => palette.id === paletteId)?.color;

    const chooseModel = (name: string) => {
        const next = models.find((option) => option.name === name) ?? models[0];
        setModelName(next.name);
        if (!next.palette_ids.includes(paletteId)) {
            setPaletteId(next.default_palette_id ?? next.palette_ids[0]);
        }
    };

    useEffect(() => {
        const controller = new AbortController();
        setLoading(true);
        postJson<{ html?: string; image?: string }>(
            `/screens/${screenId}/preview`,
            { model: model.name, palette: paletteId, format },
            controller.signal,
        )
            .then((response) => {
                setRendered({ format, content: (format === 'html' ? response.html : response.image) ?? '' });
                setError(null);
            })
            .catch((reason: Error) => {
                if (reason.name !== 'AbortError') {
                    setError(reason.message);
                }
            })
            .finally(() => {
                if (!controller.signal.aborted) {
                    setLoading(false);
                }
            });

        return () => controller.abort();
    }, [screenId, version, model.name, paletteId, format]);

    return (
        <div className="space-y-3">
            <div className="flex flex-wrap items-end gap-2">
                <Select
                    size="sm"
                    label="Model"
                    value={model.name}
                    onValueChange={chooseModel}
                    className="min-w-48 flex-1"
                >
                    {models.map((option) => (
                        <Select.Option key={option.name} value={option.name}>
                            {option.label} · {option.width}×{option.height}
                        </Select.Option>
                    ))}
                </Select>
                <Select
                    size="sm"
                    label="Palette"
                    value={paletteId}
                    onValueChange={setPaletteId}
                    className="min-w-40 flex-1"
                >
                    {model.palette_ids.map((id) => (
                        <Select.Option key={id} value={id}>
                            {palettes.find((palette) => palette.id === id)?.name ?? id}
                        </Select.Option>
                    ))}
                </Select>
                <Radio.Group
                    variant="segmented"
                    size="sm"
                    value={format}
                    onValueChange={(value) => setFormat(value as Format)}
                    aria-label="Preview format"
                >
                    <Radio value="html" label="HTML" />
                    <Radio value="image" label="Image" />
                </Radio.Group>
                <Modal.Trigger name="screen-preview-full">
                    <Button size="sm" icon={ArrowsPointingOutIcon} disabled={!rendered}>
                        Scale
                    </Button>
                </Modal.Trigger>
            </div>

            <div ref={box} className="w-full">
                <div
                    className="relative overflow-hidden rounded-md border border-zinc-200 bg-white dark:border-zinc-600"
                    style={{
                        width: Math.round(model.width * scale) + 2,
                        height: Math.round(model.height * scale) + 2,
                    }}
                >
                    {rendered ? (
                        <RenderedContent
                            rendered={rendered}
                            model={model}
                            scale={scale}
                            dimmed={loading}
                            grayscale={grayscale}
                        />
                    ) : (
                        !error && (
                            <div className="flex size-full items-center justify-center">
                                <Text variant="subtle">Rendering…</Text>
                            </div>
                        )
                    )}
                </div>
            </div>

            {rendered && <FullSizeModal rendered={rendered} model={model} grayscale={grayscale} />}

            {error && (
                <Callout icon={ExclamationTriangleIcon} color="red" className="wrap-anywhere">
                    {error}
                </Callout>
            )}
        </div>
    );
}

// Scales snap down to whole 5% steps: arbitrary fractions like 0.74 blur the recipes' pixel fonts.
function cleanScale(fit: number): number {
    return Math.max(0.05, Math.floor(Math.min(1, fit) * 20) / 20);
}

const modalChromeWidth = 96;
const modalChromeHeight = 140;

/** The preview at 100%, or at the largest clean scale that fits the window. */
function FullSizeModal({ rendered, model, grayscale }: { rendered: Rendered; model: ModelOption; grayscale: boolean }) {
    const [viewport, setViewport] = useState({ width: 0, height: 0 });

    useEffect(() => {
        const resize = () => setViewport({ width: window.innerWidth, height: window.innerHeight });
        resize();
        window.addEventListener('resize', resize);

        return () => window.removeEventListener('resize', resize);
    }, []);

    const scale = cleanScale(
        Math.min(
            (viewport.width - modalChromeWidth) / model.width,
            (viewport.height - modalChromeHeight) / model.height,
        ),
    );

    return (
        <Modal name="screen-preview-full" className="max-w-none space-y-4">
            <Heading size="lg">
                {model.label} · {model.width}×{model.height} · {Math.round(scale * 100)}%
            </Heading>
            <div
                className="overflow-hidden border border-zinc-200 bg-white dark:border-zinc-600"
                style={{ width: Math.round(model.width * scale) + 2, height: Math.round(model.height * scale) + 2 }}
            >
                <RenderedContent rendered={rendered} model={model} scale={scale} dimmed={false} grayscale={grayscale} />
            </div>
        </Modal>
    );
}

function RenderedContent({
    rendered,
    model,
    scale,
    dimmed,
    grayscale,
}: {
    rendered: Rendered;
    model: ModelOption;
    scale: number;
    dimmed: boolean;
    grayscale: boolean;
}) {
    return rendered.format === 'image' ? (
        <img
            src={rendered.content}
            alt="Rendered preview"
            className={`size-full object-contain transition-opacity ${dimmed ? 'opacity-50' : ''}`}
        />
    ) : (
        <HtmlFrame
            html={rendered.content}
            width={model.width}
            height={model.height}
            scale={scale}
            dimmed={dimmed}
            grayscale={grayscale}
        />
    );
}

/**
 * The recipe's markup at the device's size, scaled. Sandboxed with scripts allowed but
 * without same-origin, so recipe code runs in an opaque origin and can't reach the app.
 */
function HtmlFrame({
    html,
    width,
    height,
    scale,
    dimmed,
    grayscale,
}: {
    html: string;
    width: number;
    height: number;
    scale: number;
    dimmed: boolean;
    grayscale: boolean;
}) {
    return (
        <div className={`size-full overflow-hidden transition-opacity ${dimmed ? 'opacity-50' : ''}`}>
            <iframe
                srcDoc={html}
                sandbox="allow-scripts"
                title="Rendered preview"
                className="pointer-events-none origin-top-left border-0"
                style={{ width, height, transform: `scale(${scale})`, filter: grayscale ? 'grayscale(1)' : undefined }}
            />
        </div>
    );
}
