import { Badge, type BadgeColor, Button, Heading, Input, Modal, modal, Table, Text } from '@fluxui-dev/react';
import { InformationCircleIcon, MagnifyingGlassIcon, TrashIcon } from '@heroicons/react/24/outline';
import { router, usePoll } from '@inertiajs/react';
import { type ReactNode, useEffect, useRef, useState } from 'react';
import AppLayout from '@/layouts/AppLayout';
import DeviceLayout from '@/layouts/DeviceLayout';
import { type Device, type DeviceLog, deviceName } from '@/types/device';

interface Props {
    device: Device;
    logs: DeviceLog[];
    search: string | null;
}

export default function Logs({ device, logs, search: initialSearch }: Props) {
    const [search, setSearch] = useState(initialSearch ?? '');
    const [selected, setSelected] = useState<LogEntry | null>(null);
    const entries = logs.map(normalize);
    const url = `/devices/${device.id}/logs`;

    usePoll(10_000, { only: ['logs'] });
    useDebouncedSearch(url, search);

    const show = (entry: LogEntry, name: string) => {
        setSelected(entry);
        modal(name).open();
    };

    return (
        <DeviceLayout device={device}>
            <div className="space-y-6">
                <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-end">
                    <Input
                        icon={MagnifyingGlassIcon}
                        placeholder="Search messages"
                        aria-label="Search messages"
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        clearable
                        className="w-full sm:w-72"
                    />
                    <Modal.Trigger name="clear-device-logs">
                        <Button icon={TrashIcon}>Clear logs</Button>
                    </Modal.Trigger>
                </div>

                {entries.length === 0 ? (
                    <Text variant="subtle">
                        {search.trim()
                            ? 'No logs found.'
                            : 'No logs yet. The device sends them when something goes wrong.'}
                    </Text>
                ) : (
                    <Table>
                        <Table.Columns>
                            <Table.Column>Device Time</Table.Column>
                            <Table.Column>Log Level</Table.Column>
                            <Table.Column>Device Status</Table.Column>
                            <Table.Column>Message</Table.Column>
                        </Table.Columns>
                        <Table.Rows>
                            {entries.map((entry) => (
                                <Table.Row key={entry.id}>
                                    <Table.Cell className="whitespace-nowrap">
                                        {formatTime(entry.time, device.timezone)}
                                    </Table.Cell>
                                    <Table.Cell>
                                        <Badge size="sm" color={levelColors[entry.level]}>
                                            {entry.level}
                                        </Badge>
                                    </Table.Cell>
                                    <Table.Cell className="whitespace-nowrap">
                                        <div className="flex items-center gap-2">
                                            <Badge size="sm">
                                                {entry.wifiStatus}
                                                {entry.wifiRssi != null && ` (${entry.wifiRssi}dBm)`}
                                            </Badge>
                                            {entry.hasDeviceStatus && (
                                                <InfoButton
                                                    label="Device status details"
                                                    onClick={() => show(entry, 'device-status')}
                                                />
                                            )}
                                        </div>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <div className="flex items-center gap-2">
                                            <span className="break-all whitespace-normal">{entry.message}</span>
                                            <InfoButton
                                                label="Log details"
                                                onClick={() => show(entry, 'log-details')}
                                            />
                                        </div>
                                    </Table.Cell>
                                </Table.Row>
                            ))}
                        </Table.Rows>
                    </Table>
                )}
            </div>

            <ClearLogsModal device={device} url={url} />
            <DeviceStatusModal entry={selected} />
            <LogDetailsModal entry={selected} />
        </DeviceLayout>
    );
}

Logs.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function useDebouncedSearch(url: string, search: string) {
    const applied = useRef(search);

    useEffect(() => {
        const term = search.trim();
        if (term === applied.current.trim()) {
            return;
        }

        const timer = setTimeout(() => {
            applied.current = search;
            router.get(url, term ? { search: term } : {}, {
                preserveState: true,
                preserveScroll: true,
                replace: true,
                only: ['logs', 'search'],
            });
        }, 300);

        return () => clearTimeout(timer);
    }, [url, search]);
}

function InfoButton({ label, onClick }: { label: string; onClick: () => void }) {
    return <Button icon={InformationCircleIcon} variant="ghost" size="xs" aria-label={label} onClick={onClick} />;
}

function ClearLogsModal({ device, url }: { device: Device; url: string }) {
    const [processing, setProcessing] = useState(false);

    const clear = () =>
        router.delete(url, {
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => setProcessing(false),
            onSuccess: () => modal('clear-device-logs').close(),
        });

    return (
        <Modal name="clear-device-logs" className="min-w-[22rem] space-y-6">
            <div>
                <Heading size="lg">Clear logs for {deviceName(device)}?</Heading>
                <Text className="mt-2">
                    Every log for this device will be permanently deleted. This cannot be undone.
                </Text>
            </div>
            <div className="flex justify-end gap-2">
                <Modal.Close>
                    <Button variant="ghost">Cancel</Button>
                </Modal.Close>
                <Button variant="danger" onClick={clear} loading={processing}>
                    Clear logs
                </Button>
            </div>
        </Modal>
    );
}

function DeviceStatusModal({ entry }: { entry: LogEntry | null }) {
    const status = entry?.status;

    return (
        <Modal name="device-status" className="md:w-96">
            <div className="space-y-6">
                <Heading size="lg">Device Status Details</Heading>
                {status && entry && (
                    <dl className="space-y-1 text-sm">
                        <Detail label="WiFi Status">{entry.wifiStatus}</Detail>
                        <Detail label="WiFi RSSI">{entry.wifiRssi ?? 'Unknown'} dBm</Detail>
                        <Detail label="Refresh Rate">{status.refreshRate ?? 'Unknown'}s</Detail>
                        <Detail label="Time Since Sleep">{status.timeSinceSleep ?? 'Unknown'}s</Detail>
                        <Detail label="Firmware Version">{status.firmwareVersion ?? 'Unknown'}</Detail>
                        <Detail label="Special Function">{status.specialFunction ?? 'None'}</Detail>
                        <Detail label="Battery Voltage">{status.batteryVoltage ?? 'Unknown'}V</Detail>
                        <Detail label="Wakeup Reason">{status.wakeupReason ?? 'Unknown'}</Detail>
                        <Detail label="Free Heap">{status.freeHeap ?? 'Unknown'} bytes</Detail>
                        {status.maxAllocSize != null && (
                            <Detail label="Max Alloc Size">{status.maxAllocSize} bytes</Detail>
                        )}
                    </dl>
                )}
                <CloseButton />
            </div>
        </Modal>
    );
}

function LogDetailsModal({ entry }: { entry: LogEntry | null }) {
    const additional = Object.entries(entry?.additionalInfo ?? {});

    return (
        <Modal name="log-details" className="md:w-192">
            <div className="space-y-6">
                <Heading size="lg">Log Details</Heading>
                {entry && (
                    <dl className="space-y-1 text-sm">
                        <Detail label="Source File">{entry.sourceFile ?? 'Unknown'}</Detail>
                        <Detail label="Line Number">{entry.sourceLine ?? 'Unknown'}</Detail>
                        {additional.length > 0 && (
                            <div className="mt-2">
                                <dt className="mb-1 text-zinc-500">Additional Info</dt>
                                <dd className="space-y-1">
                                    {additional.map(([key, value]) => (
                                        <div key={key} className="flex justify-between gap-4">
                                            <span className="text-zinc-500">{humanize(key)}:</span>
                                            <span className="text-right break-all">{display(value)}</span>
                                        </div>
                                    ))}
                                </dd>
                            </div>
                        )}
                    </dl>
                )}
                <CloseButton />
            </div>
        </Modal>
    );
}

function Detail({ label, children }: { label: string; children: ReactNode }) {
    return (
        <div className="flex justify-between gap-4">
            <dt className="text-zinc-500">{label}:</dt>
            <dd className="text-right break-all">{children}</dd>
        </div>
    );
}

function CloseButton() {
    return (
        <div className="flex justify-end">
            <Modal.Close>
                <Button variant="ghost">Close</Button>
            </Modal.Close>
        </div>
    );
}

type LogLevel = 'Error' | 'Warning' | 'Info';

const levelColors: Record<LogLevel, BadgeColor> = { Error: 'red', Warning: 'yellow', Info: 'zinc' };

type Scalar = string | number | boolean | null;

interface DeviceStatus {
    refreshRate?: Scalar;
    timeSinceSleep?: Scalar;
    firmwareVersion?: Scalar;
    specialFunction?: Scalar;
    batteryVoltage?: Scalar;
    wakeupReason?: Scalar;
    freeHeap?: Scalar;
    maxAllocSize?: Scalar;
}

interface LogEntry {
    id: number;
    message: string;
    level: LogLevel;
    /** The device clock when it sent one, otherwise when the server stored the log. */
    time: Date;
    wifiStatus: string;
    wifiRssi?: Scalar;
    hasDeviceStatus: boolean;
    status: DeviceStatus;
    sourceFile?: Scalar;
    sourceLine?: Scalar;
    additionalInfo?: Record<string, unknown>;
}

type Json = Record<string, unknown>;

/** Firmware has sent two log formats over time: flat fields, and a nested `device_status_stamp`. */
function normalize(log: DeviceLog): LogEntry {
    const raw = parse(log.log_entry);
    const stamp = isObject(raw.device_status_stamp) ? raw.device_status_stamp : {};
    const message = text(raw.message ?? raw.log_message ?? log.log_entry);
    const wifiStatus = text(raw.wifi_status ?? stamp.wifi_status ?? 'Unknown');

    return {
        id: log.id,
        message,
        level: levelOf(message),
        time: new Date(log.device_timestamp),
        wifiStatus,
        wifiRssi: scalar(raw.wifi_signal ?? stamp.wifi_rssi_level),
        hasDeviceStatus:
            isObject(raw.device_status_stamp) || (raw.wifi_status != null && raw.wifi_status !== 'Unknown'),
        status: {
            refreshRate: scalar(raw.refresh_rate ?? stamp.refresh_rate),
            timeSinceSleep: scalar(raw.sleep_duration ?? stamp.time_since_last_sleep_start),
            firmwareVersion: scalar(raw.firmware_version ?? stamp.current_fw_version),
            specialFunction: scalar(raw.special_function ?? stamp.special_function),
            batteryVoltage: scalar(raw.battery_voltage ?? stamp.battery_voltage),
            wakeupReason: scalar(raw.wake_reason ?? stamp.wakeup_reason),
            freeHeap: scalar(raw.free_heap_size ?? stamp.free_heap_size),
            maxAllocSize: scalar(stamp.max_alloc_size),
        },
        sourceFile: scalar(raw.source_path ?? raw.log_sourcefile),
        sourceLine: scalar(raw.source_line ?? raw.log_codeline),
        additionalInfo: isObject(raw.additional_info) ? raw.additional_info : undefined,
    };
}

function parse(message: string): Json {
    try {
        const entry: unknown = JSON.parse(message);
        return isObject(entry) ? entry : {};
    } catch {
        return {};
    }
}

function isObject(value: unknown): value is Json {
    return value != null && typeof value === 'object' && !Array.isArray(value);
}

function scalar(value: unknown): Scalar | undefined {
    if (value == null) {
        return undefined;
    }

    return typeof value === 'object' ? JSON.stringify(value) : (value as Scalar);
}

function levelOf(message: string): LogLevel {
    const lower = message.toLowerCase();
    if (lower.includes('error')) {
        return 'Error';
    }

    return lower.includes('warning') ? 'Warning' : 'Info';
}

function formatTime(time: Date, timeZone: string): string {
    const parts = Object.fromEntries(
        new Intl.DateTimeFormat('en-CA', {
            timeZone,
            year: 'numeric',
            month: '2-digit',
            day: '2-digit',
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit',
            hourCycle: 'h23',
        })
            .formatToParts(time)
            .map((part) => [part.type, part.value]),
    );

    return `${parts.year}-${parts.month}-${parts.day} ${parts.hour}:${parts.minute}:${parts.second}`;
}

function humanize(key: string): string {
    return (key.charAt(0).toUpperCase() + key.slice(1)).replaceAll('_', ' ');
}

function display(value: unknown): string {
    if (value == null) {
        return 'None';
    }

    return text(value);
}

function text(value: unknown): string {
    return typeof value === 'string' ? value : JSON.stringify(value);
}
