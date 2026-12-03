import { Button, Heading, Input, Select, Switch, Text } from '@fluxui-dev/react';
import { TrashIcon } from '@heroicons/react/24/outline';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import AppLayout from '@/layouts/AppLayout';
import DeviceLayout from '@/layouts/DeviceLayout';
import { timezones } from '@/lib/timezones';
import {
    deviceName,
    type Device,
    type ModelOption,
    type PaletteOption,
    type SpecialFunction,
    type TemperatureProfile,
} from '@/types/device';

interface Props {
    device: Device;
    models: ModelOption[];
    palettes: PaletteOption[];
    device_model: string;
    device_palette: string | null;
}

type Settings = {
    name: string | null;
    model: string;
    palette: string | null;
    default_refresh_interval: number;
    special_function: SpecialFunction;
    temperature_profile: TemperatureProfile;
    maximum_compatibility: boolean;
    timezone: string;
};

type Status = 'idle' | 'saving' | 'saved' | 'error';

const specialFunctions: { value: SpecialFunction; label: string }[] = [
    { value: 'sleep', label: 'Sleep' },
    { value: 'add_wifi', label: 'Add WiFi' },
    { value: 'none', label: 'None' },
];

const temperatureProfiles: TemperatureProfile[] = ['default', 'a', 'b'];

const kindLabels: Record<string, string> = { trmnl: 'TRMNL', byod: 'Bring your own device', kindle: 'Kindle' };

const units = [
    { value: 'seconds', seconds: 1 },
    { value: 'minutes', seconds: 60 },
    { value: 'hours', seconds: 3600 },
] as const;

type Unit = (typeof units)[number]['value'];

const label = (value: string) => value.charAt(0).toUpperCase() + value.slice(1).replaceAll('_', ' ');

export default function Settings({ device, models, palettes, device_model, device_palette }: Props) {
    const { errors } = usePage().props as { errors: Partial<Record<keyof Settings, string>> };
    const [status, setStatus] = useState<Status>('idle');
    const model = models.find((option) => option.name === device_model);
    const groups = Object.entries(Object.groupBy(models, (option) => option.kind));

    const save = (changes: Partial<Settings>) => {
        setStatus('saving');
        router.put(`/devices/${device.id}/settings`, changes, {
            preserveScroll: true,
            preserveState: true,
            onSuccess: (page) => setStatus(Object.keys(page.props.errors ?? {}).length ? 'error' : 'saved'),
            onError: () => setStatus('error'),
        });
    };

    const chooseModel = (name: string) => {
        const next = models.find((option) => option.name === name);
        const keepsPalette = device_palette !== null && next?.palette_ids.includes(device_palette);
        save(keepsPalette ? { model: name } : { model: name, palette: null });
    };

    const destroy = () => {
        if (
            confirm(
                `Delete ${deviceName(device)}? It needs a soft reset and its setup run again to connect to this server.`,
            )
        ) {
            router.delete(`/devices/${device.id}`);
        }
    };

    return (
        <DeviceLayout device={device}>
            <div className="max-w-4xl space-y-10">
                <div className="flex items-center gap-3">
                    <Text variant="subtle">Changes save as you make them.</Text>
                    <SaveStatus status={status} />
                </div>

                <Section title="Display">
                    <Row label="Name" error={errors.name}>
                        <TextSetting
                            initial={device.name ?? ''}
                            placeholder={device.friendly_id}
                            onSave={(name) => save({ name: name.trim() === '' ? null : name })}
                        />
                    </Row>
                    <Row label="Device Model" error={errors.model}>
                        <Select value={device_model} onValueChange={chooseModel} className="font-mono sm:w-80">
                            {groups.map(([kind, options]) => (
                                <Select.Group key={kind} label={kindLabels[kind] ?? label(kind)}>
                                    {options?.map((option) => (
                                        <Select.Option key={option.name} value={option.name}>
                                            {option.label} · {option.width}×{option.height}
                                        </Select.Option>
                                    ))}
                                </Select.Group>
                            ))}
                        </Select>
                    </Row>
                    <Row
                        label="Palette"
                        error={errors.palette}
                        description="Changing the Device Model or the Palette converts this Device’s stored images again."
                    >
                        <Select
                            value={device_palette ?? ''}
                            onValueChange={(palette) => save({ palette })}
                            className="font-mono sm:w-80"
                        >
                            {model?.palette_ids.map((id) => (
                                <Select.Option key={id} value={id}>
                                    {palettes.find((palette) => palette.id === id)?.name ?? id}
                                </Select.Option>
                            ))}
                        </Select>
                    </Row>
                    <Row
                        label="Refresh rate"
                        error={errors.default_refresh_interval}
                        description={`How often ${deviceName(device)} polls. A screen moves on at the next poll after its duration.`}
                    >
                        <RefreshRate
                            seconds={device.default_refresh_interval}
                            onSave={(default_refresh_interval) => save({ default_refresh_interval })}
                        />
                    </Row>
                    <Row
                        label="Timezone"
                        error={errors.timezone}
                        description="Playlist schedules follow this timezone."
                    >
                        <Select
                            value={device.timezone}
                            onValueChange={(timezone) => save({ timezone })}
                            className="font-mono sm:w-80"
                        >
                            {timezones(device.timezone).map((timezone) => (
                                <Select.Option key={timezone} value={timezone}>
                                    {timezone.replaceAll('_', ' ')}
                                </Select.Option>
                            ))}
                        </Select>
                    </Row>
                </Section>

                <Section title="Firmware">
                    <Row label="Special function" description="What the device’s button does on a double press.">
                        <Select
                            value={device.special_function}
                            onValueChange={(value) => save({ special_function: value as SpecialFunction })}
                            className="font-mono sm:w-80"
                        >
                            {specialFunctions.map((option) => (
                                <Select.Option key={option.value} value={option.value}>
                                    {option.label}
                                </Select.Option>
                            ))}
                        </Select>
                    </Row>
                    <Row label="Temperature profile">
                        <Select
                            value={device.temperature_profile}
                            onValueChange={(value) => save({ temperature_profile: value as TemperatureProfile })}
                            className="font-mono sm:w-80"
                        >
                            {temperatureProfiles.map((value) => (
                                <Select.Option key={value} value={value}>
                                    {label(value)}
                                </Select.Option>
                            ))}
                        </Select>
                    </Row>
                    <Row
                        label="Maximum compatibility"
                        description="Slower, more conservative display refreshes for older panels."
                    >
                        <Switch
                            aria-label="Maximum compatibility"
                            checked={device.maximum_compatibility}
                            onCheckedChange={(maximum_compatibility) => save({ maximum_compatibility })}
                        />
                    </Row>
                </Section>

                <Section title="Danger zone">
                    <Row
                        label="Delete device"
                        description="Removes the device with its playlist and logs. To connect it again, soft reset the device and run its setup."
                    >
                        <Button variant="danger" icon={TrashIcon} onClick={destroy}>
                            Delete device
                        </Button>
                    </Row>
                </Section>
            </div>
        </DeviceLayout>
    );
}

Settings.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function SaveStatus({ status }: { status: Status }) {
    const text = { idle: '', saving: 'Saving…', saved: 'Saved', error: 'Not saved' }[status];
    const color = status === 'error' ? 'text-red-600 dark:text-red-400' : 'text-zinc-500';

    return (
        <span role="status" className={`text-sm ${color}`}>
            {text}
        </span>
    );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section>
            <Heading size="lg" level={2} className="mb-3 text-xl font-bold">
                {title}
            </Heading>
            <div className="divide-y divide-zinc-200 border-t border-zinc-200 dark:divide-zinc-700 dark:border-zinc-700">
                {children}
            </div>
        </section>
    );
}

function Row({
    label,
    description,
    error,
    children,
}: {
    label: string;
    description?: string;
    error?: string;
    children: ReactNode;
}) {
    return (
        <div className="grid gap-2 py-4 sm:grid-cols-[13rem_1fr] sm:items-start">
            <Text variant="strong" className="sm:pt-2">
                {label}
            </Text>
            <div className="space-y-2">
                {children}
                {error && <Text className="text-sm text-red-600 dark:text-red-400">{error}</Text>}
                {description && (
                    <Text size="sm" variant="subtle" className="max-w-md">
                        {description}
                    </Text>
                )}
            </div>
        </div>
    );
}

/** Saves after typing pauses, or when the field loses focus. */
function useDebouncedSave<T>(onSave: (value: T) => void, delay = 600) {
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
    const pending = useRef<{ value: T } | null>(null);

    const flush = () => {
        clearTimeout(timer.current);
        if (pending.current) {
            onSave(pending.current.value);
            pending.current = null;
        }
    };

    const schedule = (value: T) => {
        pending.current = { value };
        clearTimeout(timer.current);
        timer.current = setTimeout(flush, delay);
    };

    useEffect(() => () => clearTimeout(timer.current), []);

    return { schedule, flush };
}

function TextSetting({
    initial,
    placeholder,
    onSave,
}: {
    initial: string;
    placeholder?: string;
    onSave: (value: string) => void;
}) {
    const [value, setValue] = useState(initial);
    const { schedule, flush } = useDebouncedSave(onSave);

    return (
        <Input
            value={value}
            placeholder={placeholder}
            onChange={(event) => {
                setValue(event.target.value);
                schedule(event.target.value);
            }}
            onBlur={flush}
            className="sm:w-80"
        />
    );
}

function RefreshRate({ seconds, onSave }: { seconds: number; onSave: (seconds: number) => void }) {
    const initialUnit = [...units].reverse().find((unit) => seconds % unit.seconds === 0) ?? units[0];
    const [amount, setAmount] = useState(String(seconds / initialUnit.seconds));
    const [unit, setUnit] = useState<Unit>(initialUnit.value);
    const { schedule, flush } = useDebouncedSave(onSave);

    const toSeconds = (value: string, unitName: Unit) =>
        Math.round(Number(value) * (units.find((option) => option.value === unitName)?.seconds ?? 1));

    return (
        <div className="flex items-center gap-3">
            <Text>every</Text>
            <Input
                type="number"
                min={1}
                value={amount}
                onChange={(event) => {
                    setAmount(event.target.value);
                    if (event.target.value !== '') {
                        schedule(toSeconds(event.target.value, unit));
                    }
                }}
                onBlur={flush}
                className="w-24 font-mono"
                aria-label="Refresh rate"
            />
            <Select
                value={unit}
                onValueChange={(value) => {
                    setUnit(value as Unit);
                    onSave(toSeconds(amount, value as Unit));
                }}
                className="w-36 font-mono"
                aria-label="Refresh rate unit"
            >
                {units.map((option) => (
                    <Select.Option key={option.value} value={option.value}>
                        {option.value}
                    </Select.Option>
                ))}
            </Select>
        </div>
    );
}
