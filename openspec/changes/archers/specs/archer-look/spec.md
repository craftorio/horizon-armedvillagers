## ADDED Requirements

### Requirement: A guard with a ranged weapon carries no shield

The base mod SHALL NOT put a shield in the off hand of a guard that holds a bow or a crossbow in its main hand.

#### Scenario: An archer after a reload

- **WHEN** an archer's chunk loads again and the base mod arms its guards
- **THEN** the archer keeps an empty off hand

### Requirement: The base mod has no archer code of its own

The base mod SHALL NOT give any guard a crossbow or a ranged role itself; archers come only from the archers mod.

#### Scenario: The base mod alone

- **WHEN** the base mod runs without the archers mod
- **THEN** every guard carries a sword, and every second one a shield, as before

### Requirement: Clients see what a guard does with a ranged weapon

The base mod's synced attachment `armed_villagers:guard_look` SHALL carry a field `ranged`: none, drawing a bow,
charging a crossbow, or holding a charged crossbow. The server SHALL write it only when it changes. A value saved
or sent without the field SHALL read as none.

#### Scenario: An archer starts to charge

- **WHEN** an archer starts to charge its crossbow
- **THEN** the clients that see it receive `ranged` as charging, at most one tick later

#### Scenario: No sync each tick

- **WHEN** a guard's ranged state does not change during a level tick
- **THEN** the server writes nothing to the attachment

### Requirement: Archers are drawn with ranged arm poses

On the client, the guard model SHALL pose the arms as vanilla's humanoid bow draw while `ranged` is drawing a bow,
as the crossbow charge while charging, and as the crossbow hold while holding a charged crossbow, and SHALL show
the quiver while the guard holds a bow or a crossbow. A pose MAY start a tick late but SHALL NOT skip its start.

#### Scenario: An archer aims

- **WHEN** a player watches an archer charge and then aim its crossbow
- **THEN** the archer's arms show the charge, then the hold, and the quiver is on its back
