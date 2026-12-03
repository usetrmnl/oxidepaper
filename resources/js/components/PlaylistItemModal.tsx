import { Button, Heading, Input, Modal, modal, Select, Text } from '@fluxui-dev/react';
import { PlusIcon, TrashIcon } from '@heroicons/react/24/outline';
import { Link, router } from '@inertiajs/react';
import { useState } from 'react';
import MashupEditor, { type SlotDraft } from '@/components/MashupEditor';
import type { Device } from '@/types/device';
import {
    durationLabel,
    durationOptions,
    weekdayInitials,
    type PlaylistItem,
    type ScheduleRule,
    type ScreenOption,
} from '@/types/screen';

const DEVICE_DEFAULT = 'device-default';

export default function PlaylistItemModal({ device, screens }: { device: Device; screens: ScreenOption[] }) {
    return (
        <Modal<PlaylistItem> name="playlist-item" className="w-full max-w-xl">
            {({ payload }) => payload && <PlaylistItemForm device={device} item={payload} screens={screens} />}
        </Modal>
    );
}

function PlaylistItemForm({ device, item, screens }: { device: Device; item: PlaylistItem; screens: ScreenOption[] }) {
    const [layout, setLayout] = useState(item.layout);
    const [slots, setSlots] = useState<SlotDraft[]>(
        item.screens.map((screen) => ({ screen_id: screen.id, cell: screen.cell })),
    );
    const [duration, setDuration] = useState(item.duration);
    const [schedule, setSchedule] = useState<ScheduleRule[]>(item.schedule);
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const durations =
        durationOptions.some((option) => option.seconds === duration) || duration === null
            ? durationOptions
            : [...durationOptions, { seconds: duration, label: durationLabel(duration) }];

    const updateRule = (index: number, changes: Partial<ScheduleRule>) =>
        setSchedule(schedule.map((rule, i) => (i === index ? { ...rule, ...changes } : rule)));

    const toggleDay = (index: number, day: number) => {
        const days = schedule[index].days;
        updateRule(index, { days: days.includes(day) ? days.filter((d) => d !== day) : [...days, day] });
    };

    const save = () => {
        router.put(
            `/devices/${device.id}/playlist-items/${item.id}`,
            { layout, slots, duration, schedule },
            {
                preserveScroll: true,
                onStart: () => setProcessing(true),
                onFinish: () => setProcessing(false),
                onError: setErrors,
                onSuccess: () => modal('playlist-item').close(),
            },
        );
    };

    const ruleError = (index: number) =>
        Object.entries(errors).find(([key]) => key.startsWith(`schedule.${index}.`))?.[1];

    return (
        <div className="space-y-8">
            <Heading size="lg">{item.name}</Heading>

            <div className="space-y-3">
                <div>
                    <Text variant="strong">Layout</Text>
                    <Text variant="subtle" size="sm">
                        Show one screen, or several side by side as a mashup.
                    </Text>
                </div>
                <MashupEditor
                    layout={layout}
                    slots={slots}
                    screens={screens}
                    errors={errors}
                    onChange={(nextLayout, nextSlots) => {
                        setLayout(nextLayout);
                        setSlots(nextSlots);
                    }}
                />
            </div>

            <div className="flex items-start justify-between gap-6">
                <div>
                    <Text variant="strong">Duration</Text>
                    <Text variant="subtle" size="sm">
                        How long this item should appear before progressing playlist
                    </Text>
                    {errors.duration && (
                        <Text className="text-sm text-red-600 dark:text-red-400">{errors.duration}</Text>
                    )}
                </div>
                <Select
                    aria-label="Duration"
                    value={duration === null ? DEVICE_DEFAULT : String(duration)}
                    onValueChange={(value) => setDuration(value === DEVICE_DEFAULT ? null : Number(value))}
                    className="w-40 shrink-0"
                >
                    <Select.Option value={DEVICE_DEFAULT}>Device Default</Select.Option>
                    {durations.map((option) => (
                        <Select.Option key={option.seconds} value={String(option.seconds)}>
                            {option.label}
                        </Select.Option>
                    ))}
                </Select>
            </div>

            <div className="space-y-3">
                <div>
                    <Text variant="strong">Schedule</Text>
                    <Text variant="subtle" size="sm">
                        {schedule.length === 0
                            ? 'Shown at any time. Add a time window to limit when.'
                            : 'Show this item during…'}{' '}
                        Times are in{' '}
                        <Link href={`/devices/${device.id}/settings`} className="underline">
                            {device.timezone}
                        </Link>
                        .
                    </Text>
                </div>

                {schedule.map((rule, index) => (
                    <div key={index} className="space-y-1">
                        <div className="flex flex-wrap items-center gap-3">
                            <div className="flex gap-1">
                                {weekdayInitials.map((initial, day) => (
                                    <button
                                        key={day}
                                        type="button"
                                        aria-pressed={rule.days.includes(day)}
                                        aria-label={new Date(2023, 0, day + 1).toLocaleDateString(undefined, {
                                            weekday: 'long',
                                        })}
                                        onClick={() => toggleDay(index, day)}
                                        className={`size-8 rounded-full text-sm font-semibold transition-colors ${
                                            rule.days.includes(day)
                                                ? 'bg-zinc-900 text-white dark:bg-zinc-100 dark:text-zinc-900'
                                                : 'bg-zinc-100 text-zinc-400 dark:bg-zinc-800 dark:text-zinc-500'
                                        }`}
                                    >
                                        {initial}
                                    </button>
                                ))}
                            </div>
                            <div className="flex items-center gap-2">
                                <Input
                                    type="time"
                                    aria-label="From"
                                    value={rule.from}
                                    onChange={(event) => updateRule(index, { from: event.target.value })}
                                    className="w-28 font-mono"
                                />
                                <Text>to</Text>
                                <Input
                                    type="time"
                                    aria-label="To"
                                    value={rule.to}
                                    onChange={(event) => updateRule(index, { to: event.target.value })}
                                    className="w-28 font-mono"
                                />
                            </div>
                            <Button
                                variant="ghost"
                                size="sm"
                                icon={TrashIcon}
                                aria-label="Remove time window"
                                onClick={() => setSchedule(schedule.filter((_, i) => i !== index))}
                            />
                        </div>
                        {ruleError(index) && (
                            <Text className="text-sm text-red-600 dark:text-red-400">{ruleError(index)}</Text>
                        )}
                    </div>
                ))}

                <Button
                    size="sm"
                    icon={PlusIcon}
                    onClick={() =>
                        setSchedule([...schedule, { days: [0, 1, 2, 3, 4, 5, 6], from: '09:00', to: '17:00' }])
                    }
                >
                    Add time window
                </Button>
            </div>

            <div className="flex justify-end gap-2">
                <Modal.Close>
                    <Button variant="ghost">Cancel</Button>
                </Modal.Close>
                <Button variant="primary" loading={processing} onClick={save}>
                    Save
                </Button>
            </div>
        </div>
    );
}
