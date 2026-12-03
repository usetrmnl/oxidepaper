import { Input, Select, Switch, Text } from '@fluxui-dev/react';
import { timezones } from '@/lib/timezones';
import type { GeneralSettings, PasswordForm } from '@/types/settings';

interface FieldProps<T> {
    data: T;
    errors: Partial<Record<keyof T, string>>;
    setData: <K extends keyof T>(key: K, value: T[K]) => void;
}

export function PasswordFields<T extends PasswordForm>({
    settings,
    data,
    errors,
    setData,
}: FieldProps<T> & { settings: GeneralSettings }) {
    return (
        <div className="space-y-4">
            <div className="flex items-start justify-between gap-6">
                <div>
                    <Text className="font-medium">Require a password</Text>
                </div>
                <Switch
                    aria-label="Require a password"
                    checked={data.require_password}
                    onCheckedChange={(checked) => setData('require_password', checked)}
                />
            </div>
            {data.require_password && (
                <>
                    <Input
                        type="password"
                        label={settings.password_protected ? 'New password' : 'Password'}
                        description={
                            settings.password_protected ? 'Leave empty to keep the current password.' : undefined
                        }
                        autoComplete="new-password"
                        value={data.password ?? ''}
                        onChange={(event) => setData('password', event.target.value || null)}
                        error={errors.password}
                    />
                    <Input
                        type="password"
                        label="Confirm password"
                        autoComplete="new-password"
                        value={data.password_confirmation ?? ''}
                        onChange={(event) => setData('password_confirmation', event.target.value || null)}
                    />
                </>
            )}
            {settings.password_protected && (!data.require_password || data.password) && (
                <Input
                    type="password"
                    label="Current password"
                    description={
                        data.require_password
                            ? 'Enter the current password to change it.'
                            : 'Enter the current password to turn it off.'
                    }
                    autoComplete="current-password"
                    value={data.current_password ?? ''}
                    onChange={(event) => setData('current_password', event.target.value || null)}
                    error={errors.current_password}
                />
            )}
        </div>
    );
}

export function TimezoneField<T extends { timezone: string }>({ data, errors, setData }: FieldProps<T>) {
    return (
        <Select
            aria-label="Timezone"
            description="New devices start in this timezone, and their playlist schedules follow it. Times are always stored in UTC."
            value={data.timezone}
            onValueChange={(timezone) => setData('timezone', timezone)}
            error={errors.timezone}
            className="font-mono"
        >
            {timezones(data.timezone).map((timezone) => (
                <Select.Option key={timezone} value={timezone}>
                    {timezone.replaceAll('_', ' ')}
                </Select.Option>
            ))}
        </Select>
    );
}
