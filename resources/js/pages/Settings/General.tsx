import { Button, Heading, Text } from '@fluxui-dev/react';
import { useForm } from '@inertiajs/react';
import type { FormEvent, ReactNode } from 'react';
import { TimezoneField } from '@/components/GeneralSettingsFields';
import AppLayout from '@/layouts/AppLayout';
import SettingsLayout from '@/layouts/SettingsLayout';
import type { GeneralSettings } from '@/types/settings';

export default function General({ settings }: { settings: GeneralSettings }) {
    const form = useForm({ timezone: settings.timezone });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put('/settings/general', { preserveScroll: true });
    };

    return (
        <form onSubmit={submit} className="max-w-2xl space-y-8">
            <section className="space-y-4">
                <div>
                    <Heading level={2}>Timezone</Heading>
                    <Text variant="subtle">The timezone new devices start in.</Text>
                </div>
                <TimezoneField data={form.data} errors={form.errors} setData={form.setData} />
            </section>

            <Button type="submit" variant="primary" loading={form.processing}>
                Save
            </Button>
        </form>
    );
}

General.layout = (page: ReactNode) => (
    <AppLayout>
        <SettingsLayout>{page}</SettingsLayout>
    </AppLayout>
);
