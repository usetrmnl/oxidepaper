import { Button, Heading, Modal, modal, Select, Text } from '@fluxui-dev/react';
import { router } from '@inertiajs/react';
import { useState } from 'react';
import MashupEditor, { type SlotDraft } from '@/components/MashupEditor';
import { deviceName, type Device } from '@/types/device';
import type { MashupLayout, ScreenOption } from '@/types/screen';

interface Props {
    devices: Device[];
    screens: ScreenOption[];
    title: string;
    description: string;
    initialLayout: MashupLayout;
    initialSlots: SlotDraft[];
}

/** Adds a screen or a mashup to a device's playlist, offering a choice of device when there are several. */
export default function AddToPlaylistModal(props: Props) {
    return (
        <Modal name="add-to-playlist" className="w-full max-w-xl">
            {() => <AddToPlaylistForm {...props} />}
        </Modal>
    );
}

function AddToPlaylistForm({ devices, screens, title, description, initialLayout, initialSlots }: Props) {
    const [deviceId, setDeviceId] = useState(devices[0]?.id);
    const [layout, setLayout] = useState(initialLayout);
    const [slots, setSlots] = useState(initialSlots);
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const save = () => {
        router.post(
            `/devices/${deviceId}/playlist-items`,
            { layout, slots },
            {
                preserveScroll: true,
                onStart: () => setProcessing(true),
                onFinish: () => setProcessing(false),
                onError: setErrors,
                onSuccess: () => modal('add-to-playlist').close(),
            },
        );
    };

    return (
        <div className="space-y-6">
            <div>
                <Heading size="lg">{title}</Heading>
                <Text className="mt-1">{description}</Text>
            </div>

            {devices.length > 1 && (
                <Select label="Device" value={String(deviceId)} onValueChange={(value) => setDeviceId(Number(value))}>
                    {devices.map((device) => (
                        <Select.Option key={device.id} value={String(device.id)}>
                            {deviceName(device)}
                        </Select.Option>
                    ))}
                </Select>
            )}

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

            <div className="flex justify-end gap-2">
                <Modal.Close>
                    <Button variant="ghost">Cancel</Button>
                </Modal.Close>
                <Button variant="primary" loading={processing} onClick={save}>
                    Add
                </Button>
            </div>
        </div>
    );
}
