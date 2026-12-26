Name: eskop
Version: %{version}
Release: 1
Summary: Light email app for Gmail, Outlook, Hotmail and your own domain
License: MIT
URL: https://github.com/adrielfig/Eskop
Requires: gtk3, webkit2gtk4.1, xdg-utils
AutoReq: no

%description
%{summary}.

%install
cp -a %{tree}/. %{buildroot}

%files
/usr/bin/eskop
/usr/share/applications/*
/usr/share/icons/hicolor/256x256/apps/*
/usr/share/licenses/eskop
