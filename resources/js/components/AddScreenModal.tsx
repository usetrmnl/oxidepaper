import { Button, Heading, Modal, modal, Select, Separator, Text } from '@fluxui-dev/react';
import { PlusIcon, Squares2X2Icon } from '@heroicons/react/24/outline';
import { Form } from '@inertiajs/react';
import type { Device } from '@/types/device';
import type { ScreenOption } from '@/types/screen';

interface Props {
    device: Device;
    availableScreens: ScreenOption[];
}

export default function AddScreenModal({ device, availableScreens }: Props) {
    return (
        <Modal name="add-screen" className="w-full max-w-md">
            <div className="space-y-6">
                <div>
                    <Heading size="lg">Add a screen</Heading>
                    <Text className="mt-1">
                        Screens are shown in order, one per refresh. A mashup shows several at once.
                    </Text>
                </div>

                <Button
                    variant="primary"
                    icon={PlusIcon}
                    href={`/screens/create?device=${device.id}`}
                    className="w-full"
                >
                    Add a new Screen
                </Button>

                <Separator text="or add an existing one" />

                {availableScreens.length === 0 ? (
                    <Text variant="subtle">No screens yet. Add a new screen first.</Text>
                ) : (
                    <>
                        <Form
                            action={`/devices/${device.id}/playlist-items`}
                            method="post"
                            options={{ preserveScroll: true }}
                            onSuccess={() => modal('add-screen').close()}
                            className="flex items-end gap-2"
                        >
                            {({ processing }) => (
                                <>
                                    <div className="min-w-0 flex-1">
                                        <Select name="slots[0][screen_id]" label="Screen" className="w-full">
                                            {availableScreens.map((screen) => (
                                                <Select.Option key={screen.id} value={screen.id}>
                                                    {screen.name}
                                                </Select.Option>
                                            ))}
                                        </Select>
                                    </div>
                                    <Button type="submit" loading={processing}>
                                        Add
                                    </Button>
                                </>
                            )}
                        </Form>

                        <Button
                            icon={Squares2X2Icon}
                            className="w-full"
                            onClick={() => {
                                modal('add-screen').close();
                                modal('add-to-playlist').open();
                            }}
                        >
                            Combine screens in a mashup
                        </Button>
                    </>
                )}
            </div>
        </Modal>
    );
}
