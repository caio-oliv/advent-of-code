set default-list

[arg('year', pattern='y\d{4}')]
[arg('day', pattern='day\d{2}')]
[arg('part', pattern='1|first|2|second')]
@run year day part='first':
    cargo run --package '{{ year }}' --bin '{{ day }}' -- --part '{{ part }}'
