insert into "state"  (name)
    select * from unnest(
        array[
        'Andhra Pradesh',
        'Arunachal Pradesh',
        'Assam',
        'Bangladesh',
        'Bihar',
        'Chandigarh',
        'Chhattisgarh',
        'Delhi',
        'Goa',
        'Gujarat',
        'Haryana',
        'Himachal Pradesh',
        'Jammu and Kashmir',
        'Jharkhand',
        'Karnataka',
        'Kerala',
        'Ladakh',
        'Madhya Pradesh',
        'Maharashtra',
        'Manipur',
        'Meghalaya',
        'Mizoram',
        'Nagaland',
        'Odisha',
        'Puducherry',
        'Punjab',
        'Rajasthan',
        'Sikkim',
        'Tamil Nadu',
        'Telangana',
        'Tripura',
        'Uttar Pradesh',
        'Uttarakhand',
        'West Bengal',
        'Unknown'
        ]::text[]
    );


insert into "train_type"  (code, name) 
    select * from unnest(
        array[
            'BR',
            'CR',
            'ECR',
            'ECOR',
            'ER',
            'KR',
            'NCR',
            'NER',
            'NWR',
            'NFR',
            'NR',
            'PR',
            'SCR',
            'SCOR',
            'SECR',
            'SER',
            'SWR',
            'SR',
            'SLR',
            'WCR',
            'WR',
            'UKN'
        ]::text[],
        array[
            'Bangladesh',
            'Central Railway',
            'East Central Railway',
            'East Coast Railway',
            'Eastern Railway',
            'Konkan Railway',
            'North Central Railway',
            'North Eastern Railway',
            'North Western Railway',
            'Northeast Frontier Railway',
            'Northern Railway',
            'Pakistan',
            'South Central Railway',
            'South Coast Railway',
            'South East Central Railway',
            'South Eastern Railway',
            'South Western Railway',
            'Southern Railway',
            'Sri Lanka',
            'West Central Railway',
            'Western Railway',
            'Unknown'
        ]::text[])
    AS t(code, name);

insert into "station_type"  (typ)
    select * from unnest(
        array[
            'unknown',
            'terminus',
            'junction',
            'regular',
            'workshop',
            'port',
            'shed',
            'yard',
            'siding',
            'cabin',
            'depot',
            'point'
        ]::text[]
    );

