export interface GeneralSettings {
    timezone: string;
    password_protected: boolean;
}

export interface PasswordForm {
    require_password: boolean;
    password: string | null;
    password_confirmation: string | null;
    current_password: string | null;
}

export type SetupStep = 'password' | 'timezone' | 'server_url';

export interface TwoFactorSettings {
    available: boolean;
    enabled: boolean;
    setup: { qr_code: string; key: string } | null;
    recovery_codes_left: number | null;
}
