import { Text } from '@fluxui-dev/react';
import { deviceName, type Device } from '@/types/device';

export default function DeviceScreen({ device, imageUrl }: { device: Device; imageUrl: string | null }) {
    const width = device.width ?? 800;
    const height = device.height ?? 480;

    return (
        <div
            className="overflow-hidden rounded-md border border-zinc-200 bg-white shadow-xs dark:border-zinc-600"
            style={{ aspectRatio: `${width} / ${height}` }}
        >
            {imageUrl ? (
                <img
                    src={imageUrl}
                    alt={`Current screen of ${deviceName(device)}`}
                    className="size-full object-contain"
                />
            ) : (
                <div className="flex size-full items-center justify-center">
                    <Text variant="subtle">Nothing shown yet</Text>
                </div>
            )}
        </div>
    );
}
