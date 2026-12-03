import { Button, Select, Text } from '@fluxui-dev/react';
import { XMarkIcon } from '@heroicons/react/20/solid';
import { useState, type ReactNode } from 'react';
import {
    cellArea,
    cellsOverlap,
    fixedLayouts,
    type GridCell,
    type MashupLayout,
    type ScreenOption,
} from '@/types/screen';

/** A slot being edited: its screen, once chosen, and for the grid layout the cells it covers. */
export type SlotDraft = {
    screen_id: number | null;
    cell: GridCell | null;
};

interface Props {
    layout: MashupLayout;
    slots: SlotDraft[];
    screens: ScreenOption[];
    errors: Record<string, string>;
    onChange: (layout: MashupLayout, slots: SlotDraft[]) => void;
}

const gridIcon = ['1 / 1 / 4 / 3', '1 / 3 / 2 / 4', '2 / 3 / 3 / 4', '3 / 3 / 4 / 4'];

/** Picks a mashup layout and the screen in each of its slots, placing them freely on the 3x3 grid. */
export default function MashupEditor({ layout, slots, screens, errors, onChange }: Props) {
    const choose = (next: MashupLayout) => {
        if (next === layout) {
            return;
        }
        if (next === '3x3') {
            onChange(next, []);
            return;
        }

        const count = fixedLayouts.find((option) => option.layout === next)!.areas.length;
        onChange(
            next,
            Array.from({ length: count }, (_, index) => ({ screen_id: slots[index]?.screen_id ?? null, cell: null })),
        );
    };

    return (
        <div className="space-y-4">
            <div className="flex flex-wrap gap-1.5" role="group" aria-label="Layout">
                {fixedLayouts.map((option) => (
                    <LayoutButton
                        key={option.layout}
                        label={option.label}
                        pressed={layout === option.layout}
                        onClick={() => choose(option.layout)}
                    >
                        <LayoutIcon areas={option.areas} tracks={2} />
                    </LayoutButton>
                ))}
                <LayoutButton label="Custom grid" pressed={layout === '3x3'} onClick={() => choose('3x3')}>
                    <LayoutIcon areas={gridIcon} tracks={3} />
                </LayoutButton>
            </div>

            {layout === '3x3' ? (
                <GridEditor
                    slots={slots}
                    screens={screens}
                    errors={errors}
                    onChange={(next) => onChange(layout, next)}
                />
            ) : (
                <FixedEditor
                    areas={fixedLayouts.find((option) => option.layout === layout)!.areas}
                    slots={slots}
                    screens={screens}
                    errors={errors}
                    onChange={(next) => onChange(layout, next)}
                />
            )}

            {errors.slots && <ErrorText>{errors.slots}</ErrorText>}
        </div>
    );
}

function LayoutButton({
    label,
    pressed,
    onClick,
    children,
}: {
    label: string;
    pressed: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            title={label}
            aria-label={label}
            aria-pressed={pressed}
            onClick={onClick}
            className={`rounded-md border p-1.5 transition-colors ${
                pressed
                    ? 'border-zinc-900 bg-zinc-900 text-white dark:border-zinc-100 dark:bg-zinc-100 dark:text-zinc-900'
                    : 'border-zinc-300 text-zinc-400 hover:text-zinc-600 dark:border-zinc-600 dark:text-zinc-500 dark:hover:text-zinc-300'
            }`}
        >
            {children}
        </button>
    );
}

function LayoutIcon({ areas, tracks }: { areas: string[]; tracks: number }) {
    return (
        <div
            className="grid aspect-5/3 w-10 gap-0.5"
            style={{ gridTemplateColumns: `repeat(${tracks}, 1fr)`, gridTemplateRows: `repeat(${tracks}, 1fr)` }}
        >
            {areas.map((area) => (
                <div key={area} className="rounded-[1px] bg-current" style={{ gridArea: area }} />
            ))}
        </div>
    );
}

function Canvas({ tracks, children }: { tracks: number; children: ReactNode }) {
    return (
        <div
            className="grid aspect-5/3 gap-2 rounded-md border-2 border-zinc-900 bg-white p-2 dark:border-zinc-100 dark:bg-zinc-900"
            style={{ gridTemplateColumns: `repeat(${tracks}, 1fr)`, gridTemplateRows: `repeat(${tracks}, 1fr)` }}
        >
            {children}
        </div>
    );
}

function FixedEditor({
    areas,
    slots,
    screens,
    errors,
    onChange,
}: {
    areas: string[];
    slots: SlotDraft[];
    screens: ScreenOption[];
    errors: Record<string, string>;
    onChange: (slots: SlotDraft[]) => void;
}) {
    return (
        <Canvas tracks={2}>
            {areas.map((area, index) => (
                <div
                    key={area}
                    style={{ gridArea: area }}
                    className="flex min-w-0 flex-col justify-center gap-1 rounded-sm bg-zinc-100 p-2 dark:bg-zinc-800"
                >
                    <ScreenSelect
                        label={areas.length === 1 ? 'Screen' : `Screen ${index + 1}`}
                        value={slots[index]?.screen_id ?? null}
                        screens={screens}
                        onChange={(screen_id) =>
                            onChange(slots.map((slot, i) => (i === index ? { ...slot, screen_id } : slot)))
                        }
                    />
                    {errors[`slots.${index}.screen_id`] && <ErrorText>{errors[`slots.${index}.screen_id`]}</ErrorText>}
                </div>
            ))}
        </Canvas>
    );
}

type Point = { col: number; row: number };

function spanning(a: Point, b: Point): GridCell {
    return {
        col: Math.min(a.col, b.col),
        row: Math.min(a.row, b.row),
        col_span: Math.abs(a.col - b.col) + 1,
        row_span: Math.abs(a.row - b.row) + 1,
    };
}

const gridPoints: Point[] = [1, 2, 3].flatMap((row) => [1, 2, 3].map((col) => ({ col, row })));

/** Places screens on the 3x3 grid: click the cell a screen starts on, then the cell it ends on. */
function GridEditor({
    slots,
    screens,
    errors,
    onChange,
}: {
    slots: SlotDraft[];
    screens: ScreenOption[];
    errors: Record<string, string>;
    onChange: (slots: SlotDraft[]) => void;
}) {
    const [anchor, setAnchor] = useState<Point | null>(null);
    const [hover, setHover] = useState<Point | null>(null);
    const [problem, setProblem] = useState<string | null>(null);

    const placed = slots.flatMap((slot) => (slot.cell ? [slot.cell] : []));
    const covered = (point: Point) => placed.some((cell) => cellsOverlap(cell, { ...point, col_span: 1, row_span: 1 }));
    const selection = anchor ? spanning(anchor, hover ?? anchor) : null;

    const pick = (point: Point) => {
        setProblem(null);
        if (!anchor) {
            setAnchor(point);
            return;
        }

        const cell = spanning(anchor, point);
        setAnchor(null);
        if (placed.some((other) => cellsOverlap(other, cell))) {
            setProblem('That area overlaps a screen that is already placed.');
            return;
        }
        onChange([...slots, { screen_id: null, cell }]);
    };

    return (
        <div className="space-y-2">
            <Text variant="subtle" size="sm">
                {anchor
                    ? 'Now click the cell where this screen should end.'
                    : 'Click the cell a screen starts on, then the cell it ends on. Click a cell twice for a single tile.'}
            </Text>

            <Canvas tracks={3}>
                {gridPoints
                    .filter((point) => !covered(point))
                    .map((point) => {
                        const selected = selection && cellsOverlap(selection, { ...point, col_span: 1, row_span: 1 });

                        return (
                            <button
                                key={`${point.col}-${point.row}`}
                                type="button"
                                aria-label={`Column ${point.col}, row ${point.row}`}
                                style={{ gridArea: `${point.row} / ${point.col}` }}
                                onClick={() => pick(point)}
                                onMouseEnter={() => setHover(point)}
                                onFocus={() => setHover(point)}
                                className={`rounded-sm border-2 border-dashed transition-colors ${
                                    selected
                                        ? 'border-zinc-900 bg-zinc-300 dark:border-zinc-100 dark:bg-zinc-600'
                                        : 'border-zinc-300 hover:border-zinc-500 dark:border-zinc-600'
                                }`}
                            />
                        );
                    })}

                {slots.map((slot, index) =>
                    slot.cell ? (
                        <div
                            key={cellArea(slot.cell)}
                            style={{ gridArea: cellArea(slot.cell) }}
                            className="flex min-w-0 items-start gap-1 rounded-sm bg-zinc-100 p-2 dark:bg-zinc-800"
                        >
                            <div className="min-w-0 flex-1 space-y-1">
                                <ScreenSelect
                                    label={`Screen ${index + 1}`}
                                    value={slot.screen_id}
                                    screens={screens}
                                    onChange={(screen_id) =>
                                        onChange(
                                            slots.map((other, i) => (i === index ? { ...other, screen_id } : other)),
                                        )
                                    }
                                />
                                {(errors[`slots.${index}.screen_id`] ?? errors[`slots.${index}.cell`]) && (
                                    <ErrorText>
                                        {errors[`slots.${index}.screen_id`] ?? errors[`slots.${index}.cell`]}
                                    </ErrorText>
                                )}
                            </div>
                            <Button
                                variant="ghost"
                                size="sm"
                                icon={XMarkIcon}
                                aria-label={`Remove screen ${index + 1}`}
                                onClick={() => onChange(slots.filter((_, i) => i !== index))}
                            />
                        </div>
                    ) : null,
                )}
            </Canvas>

            {problem && <ErrorText>{problem}</ErrorText>}
        </div>
    );
}

function ScreenSelect({
    label,
    value,
    screens,
    onChange,
}: {
    label: string;
    value: number | null;
    screens: ScreenOption[];
    onChange: (screenId: number) => void;
}) {
    return (
        <Select
            aria-label={label}
            placeholder="Choose a screen…"
            size="sm"
            value={value === null ? '' : String(value)}
            onValueChange={(next) => onChange(Number(next))}
        >
            {screens.map((screen) => (
                <Select.Option key={screen.id} value={String(screen.id)}>
                    {screen.name}
                </Select.Option>
            ))}
        </Select>
    );
}

function ErrorText({ children }: { children: ReactNode }) {
    return <Text className="text-sm text-red-600 dark:text-red-400">{children}</Text>;
}
