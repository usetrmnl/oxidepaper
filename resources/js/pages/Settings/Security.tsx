import { Button, Heading, Text } from '@fluxui-dev/react';
import { useForm } from '@inertiajs/react';
import type { FormEvent, ReactNode } from 'react';
import { PasswordFields } from '@/components/GeneralSettingsFields';
import { OtherDevicesSection, TwoFactorSection } from '@/components/SecuritySettings';
import AppLayout from '@/layouts/AppLayout';
import SettingsLayout from '@/layouts/SettingsLayout';
import type { GeneralSettings, PasswordForm, TwoFactorSettings } from '@/types/settings';

interface Props {
    settings: GeneralSettings;
    two_factor: TwoFactorSettings;
}

export default function Security({ settings, two_factor }: Props) {
    const form = useForm<PasswordForm>({
        require_password: settings.password_protected,
        password: null,
        password_confirmation: null,
        current_password: null,
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put('/settings/security', {
            preserveScroll: true,
            onSuccess: () => form.reset('password', 'password_confirmation', 'current_password'),
        });
    };

    return (
        <div className="max-w-2xl space-y-8">
            <form onSubmit={submit} className="space-y-4">
                <div>
                    <Heading level={2}>Admin password</Heading>
                    <Text variant="subtle">
                        Without a password, anyone who can reach this server is logged in as the admin.
                    </Text>
                </div>
                <PasswordFields settings={settings} data={form.data} errors={form.errors} setData={form.setData} />
                <Button type="submit" variant="primary" loading={form.processing}>
                    Save
                </Button>
            </form>

            <TwoFactorSection twoFactor={two_factor} />
            {two_factor.available && <OtherDevicesSection />}
        </div>
    );
}

Security.layout = (page: ReactNode) => (
    <AppLayout>
        <SettingsLayout>{page}</SettingsLayout>
    </AppLayout>
);
